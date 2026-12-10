use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::errors::Status;
use laravel::model::row;
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::config::dam::Dam;
use crate::models::{Asset, Derivative, Preset};
use crate::support::imaging::{self, FormatChoice, OutputFormat};
use crate::support::transformations::{self, Format, InvalidTransformation, Transformation};

/// The transformation the library shows in its grid, generated eagerly after uploads.
pub const THUMBNAIL: &str = "c_fill,w_400,h_400,f_auto";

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

    let presets = presets_for(asset.organization_id, transformation).await?;
    let chain = transformation.resolve(&presets).map_err(DeliveryError::from)?;
    let (format, quality) = transformations::output_settings(&chain);
    let format = format
        .or_else(|| Format::from_extension(extension))
        .ok_or_else(|| InvalidTransformation(format!("\"{extension}\" isn't a format images can be delivered as.")))
        .map_err(DeliveryError::from)?;
    let choice = match OutputFormat::from_format(format) {
        Some(format) => FormatChoice::Fixed(format),
        None => FormatChoice::Auto { accepts_webp },
    };
    let negotiated = matches!(choice, FormatChoice::Auto { .. });

    let canonical = transformation.to_string();
    let key = hex::encode(Sha256::digest(
        format!("{canonical}|{}", choice.cache_name()).as_bytes(),
    ));
    let disk = asset.location().await?.disk()?;

    let existing = Derivative::query()
        .filter(Derivative::asset_id.eq(asset.id) & Derivative::key.eq(&key))
        .first()
        .await?;
    if let Some(derivative) = existing
        && let Ok(bytes) = disk.get_with_limit(&derivative.path, 256 * 1024 * 1024).await
    {
        let mime_type = Format::from_extension(&derivative.format)
            .and_then(OutputFormat::from_format)
            .map_or("application/octet-stream", OutputFormat::mime_type);
        return Ok(Delivery {
            bytes: bytes.to_vec(),
            mime_type,
            key,
            negotiated,
        });
    }

    let dam = Dam::current();
    let source = disk
        .get_with_limit(&asset.path, dam.max_upload_mb * 1024 * 1024)
        .await?;
    let quality = quality.map_or(80, |quality| quality.value());

    let permit = RENDER_SLOTS.acquire().await?;
    let rendition =
        tokio::task::spawn_blocking(move || imaging::render(&source, &chain, choice, quality, dam.max_dimension))
            .await?
            .map_err(DeliveryError::from)?;
    drop(permit);

    let path = format!("derived/{}/{key}.{}", asset.id, rendition.format.extension());
    disk.put(&path, rendition.bytes.as_slice()).await?;
    Derivative::upsert(
        row!([Derivative {
            asset_id: asset.id,
            key: &key,
            transformation: &canonical,
            format: rendition.format.extension(),
            path: &path,
            size: rendition.bytes.len() as u64,
        }]),
        (Derivative::asset_id, Derivative::key),
        (Derivative::path, Derivative::size, Derivative::format),
    )
    .await?;

    Ok(Delivery {
        bytes: rendition.bytes,
        mime_type: rendition.format.mime_type(),
        key,
        negotiated,
    })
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
