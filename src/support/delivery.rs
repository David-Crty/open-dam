//! The instance's `/media` URLs, built and signed by the SDK under the application key, and when
//! they need a signature: private assets, fetches, and, when configured, ad-hoc transformations.

use open_dam_sdk::{FetchRequest, MediaPath, OpenDam, Transformation};

use crate::models::{OrganizationSettings, Visibility};

const SECONDS_PER_DAY: i64 = 86_400;

fn dam() -> OpenDam {
    let config = laravel::config();

    OpenDam::new(config.app.url.as_str()).with_secret(config.app.key.clone().unwrap_or_default())
}

pub fn sign(subject: &str, expires: Option<i64>) -> String {
    dam().sign(subject, expires)
}

/// Whether the path carries a signature that matches it and hasn't expired.
pub fn is_signed(path: &MediaPath, expires: Option<i64>) -> bool {
    dam().verify(path, expires, laravel::now().timestamp().as_second())
}

/// An expiry that stays the same for a whole day, so signed URLs remain cacheable.
pub fn daily_expiry() -> i64 {
    let now = laravel::now().timestamp().as_second();
    (now / SECONDS_PER_DAY + 2) * SECONDS_PER_DAY
}

/// Builds the delivery URL for an asset, signing it when its visibility or its organization's settings
/// require.
pub fn url(
    public_id: &str,
    extension: &str,
    transformation: &str,
    visibility: Visibility,
    settings: &OrganizationSettings,
) -> String {
    let dam = dam();

    if visibility == Visibility::Private {
        return dam.signed_image_url(public_id, extension, transformation, Some(daily_expiry()));
    }
    if needs_signature(transformation, settings) {
        return dam.signed_image_url(public_id, extension, transformation, None);
    }

    dam.image_url(public_id, extension, transformation)
}

pub fn fetch_url(request: &FetchRequest, transformation: &str, extension: Option<&str>) -> String {
    dam().fetch_url(request, transformation, extension)
}

/// Whether a public URL with this transformation must be signed.
pub fn needs_signature(transformation: &str, settings: &OrganizationSettings) -> bool {
    settings.signed_transformations
        && Transformation::parse(transformation).is_ok_and(|parsed| !parsed.is_presets_only())
}
