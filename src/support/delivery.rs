//! An organization's `/media` URLs, signed with its secret where they must be: private assets,
//! fetches, and, when its settings ask, ad-hoc transformations.

use open_dam_sdk::{FetchRequest, MediaPath, OpenDam, Transformation};

use crate::models::{Organization, OrganizationSettings, Visibility};

const SECONDS_PER_DAY: i64 = 86_400;

/// Builds an organization's delivery URLs and checks their signatures.
#[derive(Clone)]
pub struct MediaUrls {
    dam: OpenDam,
    signed_transformations: bool,
}

impl MediaUrls {
    pub async fn of(organization_id: u64) -> laravel::Result<Self> {
        media_urls(organization_id).await
    }

    /// An asset's URL, signed when its visibility or the organization's settings require.
    pub fn asset(&self, public_id: &str, extension: &str, transformation: &str, visibility: Visibility) -> String {
        if visibility == Visibility::Private {
            return self
                .dam
                .signed_image_url(public_id, extension, transformation, Some(daily_expiry()));
        }
        if self.needs_signature(transformation) {
            return self.dam.signed_image_url(public_id, extension, transformation, None);
        }

        self.dam.image_url(public_id, extension, transformation)
    }

    pub fn fetch(&self, request: &FetchRequest, transformation: &str, extension: Option<&str>) -> String {
        self.dam.fetch_url(request, transformation, extension)
    }

    /// Whether the path carries the organization's signature, unexpired.
    pub fn is_signed(&self, path: &MediaPath, expires: Option<i64>) -> bool {
        self.dam.verify(path, expires, laravel::now().timestamp().as_second())
    }

    /// Whether a public URL with this transformation must be signed.
    pub fn needs_signature(&self, transformation: &str) -> bool {
        self.signed_transformations
            && Transformation::parse(transformation).is_ok_and(|parsed| !parsed.is_presets_only())
    }
}

#[laravel::once]
async fn media_urls(organization_id: u64) -> laravel::Result<MediaUrls> {
    let organization = Organization::find_or_fail(organization_id).await?;
    let settings = OrganizationSettings::of(organization_id).await?;

    Ok(MediaUrls {
        dam: OpenDam::new(laravel::config().app.url.as_str()).with_secret(organization.signing_secret.as_str()),
        signed_transformations: settings.signed_transformations,
    })
}

/// An expiry that stays the same for a whole day, so signed URLs remain cacheable.
fn daily_expiry() -> i64 {
    let now = laravel::now().timestamp().as_second();
    (now / SECONDS_PER_DAY + 2) * SECONDS_PER_DAY
}
