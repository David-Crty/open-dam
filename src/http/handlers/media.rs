use laravel::prelude::*;

use crate::actions::derivatives::{self, Delivery};
use crate::actions::dynamic_images;
use crate::models::{Asset, InstanceSettings, OrganizationSettings, Visibility};
use crate::support::delivery::{self, MediaPath, MediaTarget};
use crate::support::sources::FetchRequest;
use crate::support::transformations::Transformation;

const PUBLIC_CACHE: &str = "public, max-age=31536000, immutable";
const PRIVATE_CACHE: &str = "private, max-age=86400";

#[laravel::query]
pub struct Signed {
    pub expires: Option<i64>,
}

/// Delivers an original or a transformed rendition of an asset, `/media/{s--sig--/}{transformation/}{id}.{ext}`,
/// or a Dynamic Image Transformation, `/media/s--sig--/fetch/{transformation/}{source}.{ext}`.
pub async fn show(
    Params(path): Params<String>,
    Query(signed): Query<Signed>,
    request: Request,
) -> laravel::Result<Response> {
    let media = MediaPath::parse(&path).or_abort(404)?;
    let transformation = match Transformation::parse(&media.transformation) {
        Ok(transformation) => transformation,
        Err(error) => laravel::abort!(400, "{error}"),
    };
    let accepts_webp = request
        .header("accept")
        .is_some_and(|accept| accept.contains("image/webp"));

    match &media.target {
        MediaTarget::Asset { public_id, extension } => {
            let asset = Asset::find_public(public_id).await?.or_abort(404)?;
            let visibility = asset.visibility().await?;
            let settings = OrganizationSettings::of(asset.organization_id).await?;
            check_signature(&media, signed.expires, visibility, &settings)?;
            let cache = match visibility {
                Visibility::Public => PUBLIC_CACHE,
                Visibility::Private => PRIVATE_CACHE,
            };
            let extension = extension.clone().unwrap_or_else(|| asset.extension.clone());

            if transformation.is_empty() && extension == asset.extension {
                let disk = asset.location().await?.disk()?;
                let file = disk
                    .response(&asset.path)?
                    .name(&asset.filename)
                    .content_type(&asset.mime_type);
                return Ok(file.into_response().with_header("cache-control", cache));
            }

            let delivery = derivatives::deliver(&asset, &transformation, &extension, accepts_webp).await?;
            Ok(rendition_response(delivery, cache))
        }
        MediaTarget::Fetch { source, extension } => {
            laravel::abort_unless(InstanceSettings::current().await?.dynamic_images, 404)?;
            if !media.is_signed(None) {
                laravel::abort!(401, "Dynamic image URLs must be signed.");
            }
            let request = FetchRequest::decode(source).or_abort(400)?;
            let settings = OrganizationSettings::of(request.organization).await?;
            laravel::abort_unless(settings.dynamic_images, 404)?;

            let delivery =
                dynamic_images::deliver(&request, &transformation, extension.as_deref(), accepts_webp).await?;
            Ok(rendition_response(delivery, PUBLIC_CACHE))
        }
    }
}

/// Checks the path's signature against what the visibility and settings require.
fn check_signature(
    media: &MediaPath,
    expires: Option<i64>,
    visibility: Visibility,
    settings: &OrganizationSettings,
) -> laravel::Result<()> {
    let signature_valid = media.is_signed(expires);
    if visibility == Visibility::Private && !signature_valid {
        laravel::abort!(404);
    }
    if media.signature.is_some() && !signature_valid {
        laravel::abort!(401, "The signature is invalid or has expired.");
    }
    if !signature_valid && delivery::needs_signature(&media.transformation, settings) {
        laravel::abort!(401, "Transformations must be signed, except named presets.");
    }

    Ok(())
}

fn rendition_response(delivery: Delivery, cache: &str) -> Response {
    let mut response = delivery.bytes.into_response().with_headers([
        ("content-type", delivery.mime_type.to_owned()),
        ("cache-control", cache.to_owned()),
        ("etag", format!("\"{}\"", &delivery.key[..32])),
        ("x-content-type-options", "nosniff".to_owned()),
    ]);
    if delivery.negotiated {
        response = response.with_header("vary", "Accept");
    }

    response
}
