use laravel::errors::Status;
use laravel::model::row;
use laravel::prelude::*;
use open_dam_sdk::FetchRequest;
use open_dam_sdk::transformation::{Format, Transformation};
use sha2::{Digest, Sha256};

use crate::actions::derivatives::{Delivery, DeliveryError, Plan};
use crate::models::{DynamicRendition, Organization, OrganizationSettings, StorageLocation};
use crate::support::sources;

/// A rendition seen within this long isn't marked as used again, to spare a write per request.
const TOUCH_AFTER_HOURS: i64 = 24;

#[derive(Debug, thiserror::Error, Status)]
#[error("The organization has no default storage location to save dynamic images in.")]
#[status(503)]
pub struct NoStorage;

/// Fetches a source and transforms it. The output is saved in the organization's default storage
/// location, so later requests only read it back. Without a transformation or an extension, the
/// source is passed through untouched and nothing is saved.
pub async fn deliver(
    request: &FetchRequest,
    transformation: &Transformation,
    extension: Option<&str>,
    accepts_webp: bool,
) -> laravel::Result<Delivery> {
    let source_json = request.to_json();

    if transformation.is_empty() && extension.is_none() {
        let bytes = sources::fetch(request).await?;
        let format = image::guess_format(&bytes).map_err(|_| DeliveryError::NotTransformable)?;
        return Ok(Delivery {
            mime_type: format.to_mime_type(),
            key: hex::encode(Sha256::digest(source_json.as_bytes())),
            negotiated: false,
            bytes,
        });
    }

    let extension = extension
        .map(str::to_owned)
        .or_else(|| request.source.extension())
        .filter(|extension| Format::from_extension(extension).is_some())
        .unwrap_or_else(|| "auto".to_owned());
    let plan = Plan::new(request.organization, transformation, &extension, accepts_webp).await?;
    let key = hex::encode(Sha256::digest(format!("{source_json}|{}", plan.key).as_bytes()));

    if let Some(delivery) = saved(&plan, request.organization, &key).await? {
        return Ok(delivery);
    }

    let location = StorageLocation::default_for(request.organization)
        .await?
        .ok_or(NoStorage)?;
    let rendition = plan.render(sources::fetch(request).await?).await?;
    let format = rendition.format.extension();
    let settings = OrganizationSettings::of(request.organization).await?;
    let directory = settings.dynamic_images_path.trim_matches('/');
    let path = format!("{directory}/{}/{key}.{format}", &key[..2]);
    location.disk()?.put(&path, rendition.bytes.as_slice()).await?;

    DynamicRendition::upsert(
        row!([DynamicRendition {
            organization_id: request.organization,
            storage_location_id: location.id,
            key: &key,
            source: &source_json,
            transformation: &plan.canonical,
            format,
            path: &path,
            size: rendition.bytes.len() as u64,
            last_used_at: laravel::now().timestamp(),
        }]),
        (DynamicRendition::organization_id, DynamicRendition::key),
        (
            DynamicRendition::storage_location_id,
            DynamicRendition::path,
            DynamicRendition::size,
            DynamicRendition::format,
            DynamicRendition::last_used_at,
        ),
    )
    .await?;

    Ok(plan.delivery(rendition, &key))
}

/// Reads a rendition saved earlier, if its file is still there.
async fn saved(plan: &Plan, organization_id: u64, key: &str) -> laravel::Result<Option<Delivery>> {
    let Some(mut rendition) = DynamicRendition::query()
        .filter(DynamicRendition::organization_id.eq(organization_id) & DynamicRendition::key.eq(key))
        .with(DynamicRendition::storage_location)
        .first()
        .await?
    else {
        return Ok(None);
    };
    let disk = rendition.storage_location.disk()?;
    let Some(delivery) = plan.saved(&disk, &rendition.path, &rendition.format, key).await else {
        return Ok(None);
    };

    let now = laravel::now().timestamp();
    if rendition.last_used_at < now - TOUCH_AFTER_HOURS.hours() {
        rendition.update().last_used_at(now).await?;
    }

    Ok(Some(delivery))
}

/// Deletes the dynamic images nobody requested within their organization's retention period. A
/// later request renders them again.
pub async fn purge_unused() -> laravel::Result<usize> {
    let mut count = 0;
    for organization in Organization::query().filter(Organization::is_active()).get().await? {
        let retention = i64::from(organization.settings.dynamic_images_ttl_days);
        let cutoff = laravel::now().timestamp() - (retention * 24).hours();
        let unused = DynamicRendition::query()
            .filter(DynamicRendition::organization_id.eq(organization.id) & DynamicRendition::last_used_at.lt(cutoff))
            .with(DynamicRendition::storage_location)
            .get()
            .await?;
        count += unused.len();

        for rendition in unused {
            rendition.storage_location.disk()?.delete(&rendition.path).await?;
            rendition.delete().await?;
        }
    }

    Ok(count)
}
