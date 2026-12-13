use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::errors::Status;
use laravel::model::row;
use laravel::storage::Disk;
use open_dam_sdk::transformation::{self, Format, InvalidTransformation, Operations, Quality, Transformation};
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::models::{Asset, Derivative, InstanceSettings, Preset};
use crate::support::imaging::{self, FormatChoice, OutputFormat};

/// The transformation the library shows in its grid, generated eagerly after uploads.
pub const THUMBNAIL: &str = "c_fill,w_400,h_400,f_auto";

/// The largest saved rendition read back from storage.
const SAVED_LIMIT: u64 = 256 * 1024 * 1024;

/// At most one rendering per CPU at a time, so a burst of new variants can't starve the server.
static RENDER_SLOTS: LazyLock<Semaphore> =
    LazyLock::new(|| Semaphore::new(std::thread::available_parallelism().map_or(2, usize::from)));

#[derive(Debug, thiserror::Error, Status)]
pub enum DeliveryError {
    #[error("{0}")]
    #[status(400)]
    Invalid(#[from] InvalidTransformation),
    #[error("Only raster images can be transformed.")]
    #[status(400)]
    NotTransformable,
    #[error("{0}")]
    #[status(422)]
    Imaging(#[from] imaging::ImagingError),
}

/// A rendition ready to send.
pub struct Delivery {
    pub bytes: Vec<u8>,
    pub mime_type: &'static str,
    pub key: String,
    pub negotiated: bool,
}

/// A transformation resolved into what the image pipeline runs, and the cache key of its result.
pub(crate) struct Plan {
    chain: Vec<Operations>,
    choice: FormatChoice,
    quality: u8,
    pub(crate) canonical: String,
    pub(crate) key: String,
}

impl Plan {
    /// `extension` is the one the URL asked for, which picks the format unless an `f_` parameter does.
    /// `auto` negotiates it.
    pub(crate) async fn new(
        organization_id: u64,
        transformation: &Transformation,
        extension: &str,
        accepts_webp: bool,
    ) -> laravel::Result<Self> {
        let presets = presets_for(organization_id, transformation).await?;
        let chain = transformation.resolve(&presets).map_err(DeliveryError::from)?;
        let (format, quality) = transformation::output_settings(&chain);
        let format = format
            .or_else(|| Format::parse(extension).ok())
            .ok_or_else(|| InvalidTransformation(format!("\"{extension}\" isn't a format images can be delivered as.")))
            .map_err(DeliveryError::from)?;
        let choice = match OutputFormat::from_format(format) {
            Some(format) => FormatChoice::Fixed(format),
            None => FormatChoice::Auto { accepts_webp },
        };

        let canonical = transformation.to_string();
        let key = hex::encode(Sha256::digest(
            format!("{canonical}|{}", choice.cache_name()).as_bytes(),
        ));

        Ok(Self {
            chain,
            choice,
            quality: match quality {
                Some(Quality::Value(value)) => value,
                Some(Quality::Auto) | None => 80,
            },
            canonical,
            key,
        })
    }

    fn negotiated(&self) -> bool {
        matches!(self.choice, FormatChoice::Auto { .. })
    }

    pub(crate) async fn render(&self, source: Vec<u8>) -> laravel::Result<imaging::Rendition> {
        let (chain, choice, quality) = (self.chain.clone(), self.choice, self.quality);
        let max_dimension = InstanceSettings::current().await?.max_dimension;

        let permit = RENDER_SLOTS.acquire().await?;
        let rendition =
            tokio::task::spawn_blocking(move || imaging::render(&source, &chain, choice, quality, max_dimension))
                .await?
                .map_err(DeliveryError::from)?;
        drop(permit);

        Ok(rendition)
    }

    /// Reads back a rendition of this plan saved at `path`, unless its file is gone.
    pub(crate) async fn saved(&self, disk: &Disk, path: &str, format: &str, key: &str) -> Option<Delivery> {
        let bytes = disk.get_with_limit(path, SAVED_LIMIT).await.ok()?;
        let mime_type = Format::from_extension(format)
            .and_then(OutputFormat::from_format)
            .map_or("application/octet-stream", OutputFormat::mime_type);

        Some(Delivery {
            bytes: bytes.to_vec(),
            mime_type,
            key: key.to_owned(),
            negotiated: self.negotiated(),
        })
    }

    pub(crate) fn delivery(&self, rendition: imaging::Rendition, key: &str) -> Delivery {
        Delivery {
            bytes: rendition.bytes,
            mime_type: rendition.format.mime_type(),
            key: key.to_owned(),
            negotiated: self.negotiated(),
        }
    }
}

/// Returns the asset transformed as asked, from storage when it was rendered before.
///
/// `extension` is the one the URL asked for, which picks the format unless an `f_` parameter does.
pub async fn deliver(
    asset: &Asset,
    transformation: &Transformation,
    extension: &str,
    accepts_webp: bool,
) -> laravel::Result<Delivery> {
    if !asset.is_transformable() {
        return Err(DeliveryError::NotTransformable.into());
    }

    let plan = Plan::new(asset.organization_id, transformation, extension, accepts_webp).await?;
    let disk = asset.location().await?.disk()?;

    let existing = Derivative::query()
        .filter(Derivative::asset_id.eq(asset.id) & Derivative::key.eq(&plan.key))
        .first()
        .await?;
    if let Some(derivative) = existing
        && let Some(delivery) = plan.saved(&disk, &derivative.path, &derivative.format, &plan.key).await
    {
        return Ok(delivery);
    }

    let limit = InstanceSettings::current().await?.max_upload_bytes();
    let source = disk.get_with_limit(&asset.path, limit).await?;
    let rendition = plan.render(source.to_vec()).await?;

    let path = format!("derived/{}/{}.{}", asset.id, plan.key, rendition.format.extension());
    disk.put(&path, rendition.bytes.as_slice()).await?;
    Derivative::upsert(
        row!([Derivative {
            asset_id: asset.id,
            key: &plan.key,
            transformation: &plan.canonical,
            format: rendition.format.extension(),
            path: &path,
            size: rendition.bytes.len() as u64,
        }]),
        (Derivative::asset_id, Derivative::key),
        (Derivative::path, Derivative::size, Derivative::format),
    )
    .await?;

    Ok(plan.delivery(rendition, &plan.key))
}

/// Deletes every rendition made with an organization's preset, so the next request renders the new version.
pub async fn forget_preset(organization_id: u64, name: &str) -> laravel::Result<()> {
    let component = format!("t_{name}");
    let assets = Asset::query()
        .filter(Asset::organization_id.eq(organization_id))
        .select_column(Asset::id);
    let derivatives = Derivative::query()
        .filter(Derivative::transformation.contains(&component) & Derivative::asset_id.is_in(assets))
        .with(Derivative::asset)
        .get()
        .await?;

    for derivative in derivatives {
        if !derivative.transformation.split('/').any(|part| part == component) {
            continue;
        }
        derivative
            .asset
            .location()
            .await?
            .disk()?
            .delete(&derivative.path)
            .await?;
        derivative.delete().await?;
    }

    Ok(())
}

async fn presets_for(
    organization_id: u64,
    transformation: &Transformation,
) -> laravel::Result<HashMap<String, Transformation>> {
    let names = transformation.preset_names();
    if names.is_empty() {
        return Ok(HashMap::new());
    }

    let presets = Preset::query()
        .filter(Preset::organization_id.eq(organization_id))
        .filter(Preset::name.is_in(names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>()))
        .get()
        .await?;

    presets
        .into_iter()
        .map(|preset| {
            let parsed = Transformation::parse(&preset.transformation).map_err(DeliveryError::from)?;
            Ok((preset.name, parsed))
        })
        .collect()
}
