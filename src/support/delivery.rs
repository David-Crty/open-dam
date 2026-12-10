//! Delivery URLs under `/media`, shaped like `/media/{s--signature--/}{transformation/}{public_id}.{ext}`
//! for assets, and `/media/s--signature--/fetch/{transformation/}{source}.{ext}` for Dynamic Image
//! Transformation, where `source` is a base64url [`FetchRequest`].
//!
//! Private assets, fetches, and, when configured, ad-hoc transformations need a signature: an HMAC
//! of the path (and of its `expires` timestamp, when one is set) under the application key.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::models::{OrganizationSettings, Visibility};
use crate::support::sources::FetchRequest;
use crate::support::transformations::Transformation;

const SIGNATURE_LENGTH: usize = 16;
const SECONDS_PER_DAY: i64 = 86_400;
/// The first segment of a Dynamic Image Transformation path, which no transformation component can be.
const FETCH: &str = "fetch";

/// A delivery path, split into its parts.
#[derive(Debug, PartialEq, Eq)]
pub struct MediaPath {
    pub signature: Option<String>,
    pub transformation: String,
    pub target: MediaTarget,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MediaTarget {
    Asset {
        public_id: String,
        extension: Option<String>,
    },
    Fetch {
        /// The base64url [`FetchRequest`], decoded once the signature checks out.
        source: String,
        extension: Option<String>,
    },
}

impl MediaPath {
    pub fn parse(path: &str) -> Option<Self> {
        let mut segments: Vec<&str> = path.split('/').filter(|segment| !segment.is_empty()).collect();

        let signature = match segments.first() {
            Some(first) if first.starts_with("s--") && first.ends_with("--") && first.len() > 5 => {
                let signature = first[3..first.len() - 2].to_owned();
                segments.remove(0);
                Some(signature)
            }
            _ => None,
        };

        let fetch = segments.first() == Some(&FETCH);
        if fetch {
            segments.remove(0);
        }

        let file = segments.pop()?;
        let (name, extension) = match file.rsplit_once('.') {
            Some((name, extension)) => (name, Some(extension.to_ascii_lowercase())),
            None => (file, None),
        };
        if name.is_empty() {
            return None;
        }

        let target = if fetch {
            MediaTarget::Fetch {
                source: name.to_owned(),
                extension,
            }
        } else {
            MediaTarget::Asset {
                public_id: name.to_owned(),
                extension,
            }
        };

        Some(Self {
            signature,
            transformation: segments.join("/"),
            target,
        })
    }

    /// The part of the path a signature covers: everything after the signature.
    pub fn subject(&self) -> String {
        match &self.target {
            MediaTarget::Asset { public_id, extension } => {
                subject(&self.transformation, public_id, extension.as_deref())
            }
            MediaTarget::Fetch { source, extension } => {
                fetch_subject(&self.transformation, source, extension.as_deref())
            }
        }
    }

    /// Whether the path carries a signature that matches it and hasn't expired.
    pub fn is_signed(&self, expires: Option<i64>) -> bool {
        self.signature
            .as_deref()
            .is_some_and(|signature| verify(signature, &self.subject(), expires))
    }
}

fn subject(transformation: &str, public_id: &str, extension: Option<&str>) -> String {
    let file = match extension {
        Some(extension) => format!("{public_id}.{extension}"),
        None => public_id.to_owned(),
    };

    if transformation.is_empty() {
        file
    } else {
        format!("{transformation}/{file}")
    }
}

fn fetch_subject(transformation: &str, source: &str, extension: Option<&str>) -> String {
    format!("{FETCH}/{}", subject(transformation, source, extension))
}

fn media_base() -> String {
    format!("{}/media", laravel::config().app.url.trim_end_matches('/'))
}

pub fn sign(subject: &str, expires: Option<i64>) -> String {
    let key = laravel::config().app.key.clone().unwrap_or_default();
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(b"open-dam:media|");
    mac.update(subject.as_bytes());
    if let Some(expires) = expires {
        mac.update(format!("|{expires}").as_bytes());
    }

    let digest = mac.finalize().into_bytes();
    let mut signature = URL_SAFE_NO_PAD.encode(digest);
    signature.truncate(SIGNATURE_LENGTH);
    signature
}

/// Whether a signature matches the path and hasn't expired.
pub fn verify(signature: &str, subject: &str, expires: Option<i64>) -> bool {
    if expires.is_some_and(|expires| expires < laravel::now().timestamp().as_second()) {
        return false;
    }

    let expected = sign(subject, expires);
    expected.len() == signature.len()
        && expected
            .bytes()
            .zip(signature.bytes())
            .fold(0u8, |difference, (a, b)| difference | (a ^ b))
            == 0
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
    let subject = subject(transformation, public_id, Some(extension));
    let base = media_base();

    if visibility == Visibility::Private {
        let expires = daily_expiry();
        return format!(
            "{base}/s--{}--/{subject}?expires={expires}",
            sign(&subject, Some(expires))
        );
    }

    if needs_signature(transformation, settings) {
        return format!("{base}/s--{}--/{subject}", sign(&subject, None));
    }

    format!("{base}/{subject}")
}

/// Builds the signed URL that fetches a source and transforms it. Fetch URLs never expire: the
/// output is kept, so a URL that keeps working costs nothing after its first request.
pub fn fetch_url(request: &FetchRequest, transformation: &str, extension: Option<&str>) -> String {
    let subject = fetch_subject(transformation, &request.encode(), extension);

    format!("{}/s--{}--/{subject}", media_base(), sign(&subject, None))
}

/// Whether a public URL with this transformation must be signed.
pub fn needs_signature(transformation: &str, settings: &OrganizationSettings) -> bool {
    settings.signed_transformations
        && Transformation::parse(transformation).is_ok_and(|parsed| !parsed.is_presets_only())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(public_id: &str, extension: &str) -> MediaTarget {
        MediaTarget::Asset {
            public_id: public_id.to_owned(),
            extension: Some(extension.to_owned()),
        }
    }

    #[test]
    fn it_parses_a_plain_path() {
        let path = MediaPath::parse("hero-ab12cd.jpg").unwrap();

        assert_eq!(path.signature, None);
        assert_eq!(path.transformation, "");
        assert_eq!(path.target, asset("hero-ab12cd", "jpg"));
        assert_eq!(path.subject(), "hero-ab12cd.jpg");
    }

    #[test]
    fn it_parses_signatures_and_chained_transformations() {
        let path = MediaPath::parse("s--AbC123_-xyz--/c_fill,w_100/e_grayscale/hero.WEBP").unwrap();

        assert_eq!(path.signature.as_deref(), Some("AbC123_-xyz"));
        assert_eq!(path.transformation, "c_fill,w_100/e_grayscale");
        assert_eq!(path.target, asset("hero", "webp"));
        assert_eq!(path.subject(), "c_fill,w_100/e_grayscale/hero.webp");
    }

    #[test]
    fn a_public_id_may_contain_underscores() {
        let path = MediaPath::parse("w_100/summer_sale-ab12cd.jpg").unwrap();

        assert_eq!(path.transformation, "w_100");
        assert_eq!(path.target, asset("summer_sale-ab12cd", "jpg"));
    }

    #[test]
    fn fetch_paths_carry_the_source_last() {
        let path = MediaPath::parse("s--sig--/fetch/c_fill,w_100/t_card/eyJvcmciOjF9.webp").unwrap();

        assert_eq!(path.transformation, "c_fill,w_100/t_card");
        assert_eq!(
            path.target,
            MediaTarget::Fetch {
                source: "eyJvcmciOjF9".to_owned(),
                extension: Some("webp".to_owned()),
            }
        );
        assert_eq!(path.subject(), "fetch/c_fill,w_100/t_card/eyJvcmciOjF9.webp");
    }

    #[test]
    fn it_rejects_empty_paths() {
        assert_eq!(MediaPath::parse(""), None);
        assert_eq!(MediaPath::parse("w_100/.jpg"), None);
    }
}
