use laravel::prelude::*;

use crate::actions::derivatives;
use crate::config::dam::Dam;
use crate::models::{Asset, Visibility};
use crate::support::delivery::{self, MediaPath};
use crate::support::transformations::Transformation;

const PUBLIC_CACHE: &str = "public, max-age=31536000, immutable";
const PRIVATE_CACHE: &str = "private, max-age=86400";

#[laravel::query]
pub struct Signed {
    pub expires: Option<i64>,
}

/// Delivers an original or a transformed rendition: `/media/{s--sig--/}{transformation/}{id}.{ext}`.
pub async fn show(
    Params(path): Params<String>,
    Query(signed): Query<Signed>,
    request: Request,
) -> laravel::Result<Response> {
    let media = MediaPath::parse(&path).or_abort(404)?;
    let asset = Asset::find_public(&media.public_id).await?.or_abort(404)?;
    let transformation = match Transformation::parse(&media.transformation) {
        Ok(transformation) => transformation,
        Err(error) => laravel::abort!(400, "{error}"),
    };

    let signature_valid = media
        .signature
        .as_deref()
        .is_some_and(|signature| delivery::verify(signature, &media.subject(), signed.expires));
    let visibility = asset.visibility().await?;
    if visibility == Visibility::Private && !signature_valid {
        laravel::abort!(404);
    }
    if media.signature.is_some() && !signature_valid {
        laravel::abort!(401, "The signature is invalid or has expired.");
    }
    if !signature_valid && delivery::needs_signature(&media.transformation, &Dam::current()) {
        laravel::abort!(401, "Transformations must be signed, except named presets.");
    }

    let cache = match visibility {
        Visibility::Public => PUBLIC_CACHE,
        Visibility::Private => PRIVATE_CACHE,
    };
    let extension = media.extension.clone().unwrap_or_else(|| asset.extension.clone());

    if transformation.is_empty() && extension == asset.extension {
        let disk = asset.location().await?.disk()?;
        let file = disk
            .response(&asset.path)?
            .name(&asset.filename)
            .content_type(&asset.mime_type);
        return Ok(file.into_response().with_header("cache-control", cache));
    }

    let accepts_webp = request
        .header("accept")
        .is_some_and(|accept| accept.contains("image/webp"));
    let delivery = derivatives::deliver(&asset, &transformation, &extension, accepts_webp).await?;

    let mut response = delivery.bytes.into_response().with_headers([
        ("content-type", delivery.mime_type.to_owned()),
        ("cache-control", cache.to_owned()),
        ("etag", format!("\"{}\"", &delivery.key[..32])),
        ("x-content-type-options", "nosniff".to_owned()),
    ]);
    if delivery.negotiated {
        response = response.with_header("vary", "Accept");
    }

    Ok(response)
}
