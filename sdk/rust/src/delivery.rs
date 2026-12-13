//! Delivery URLs under `/media`, shaped like `/media/{s--signature--/}{transformation/}{public_id}.{ext}`
//! for assets, and `/media/s--signature--/fetch/{transformation/}{source}.{ext}` for Dynamic Image
//! Transformation, where `source` is a base64url [`FetchRequest`].
//!
//! A signature is an HMAC of the path (and of its `expires` timestamp, when one is set) under the
//! signing secret of the organization the asset or fetch belongs to, shown in its general settings.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::fetch::FetchRequest;

const SIGNATURE_LENGTH: usize = 16;
/// The first segment of a Dynamic Image Transformation path, which no transformation component can be.
const FETCH: &str = "fetch";

/// Builds the delivery URLs of an Open DAM instance, and signs them with an organization's secret.
#[derive(Clone)]
pub struct OpenDam {
    url: String,
    secret: Option<String>,
}

impl fmt::Debug for OpenDam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenDam")
            .field("url", &self.url)
            .field("secret", &self.secret.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

impl OpenDam {
    /// For the instance at `url`, such as `https://dam.example.com`.
    pub fn new(url: impl Into<String>) -> Self {
        let url = url.into();

        Self {
            url: url.trim_end_matches('/').to_owned(),
            secret: None,
        }
    }

    /// The organization's signing secret, which every signing method needs.
    pub fn with_secret(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }

    /// The URL of an asset, transformed unless `transformation` is empty. Public assets need no
    /// signature as they are or through presets only, nor with any transformation unless their
    /// organization requires signed transformations.
    pub fn image_url(&self, public_id: &str, extension: &str, transformation: &str) -> String {
        format!(
            "{}/{}",
            self.media(),
            subject(transformation, public_id, Some(extension))
        )
    }

    /// The signed URL of an asset. Private assets need an `expires` Unix timestamp, after which the
    /// URL stops working.
    ///
    /// # Panics
    ///
    /// Panics without a secret, see [`OpenDam::with_secret`].
    pub fn signed_image_url(
        &self,
        public_id: &str,
        extension: &str,
        transformation: &str,
        expires: Option<i64>,
    ) -> String {
        self.signed(&subject(transformation, public_id, Some(extension)), expires)
    }

    /// The signed URL that fetches a source and transforms it. Fetch URLs never expire: the output
    /// is kept, so a URL that keeps working costs nothing after its first request.
    ///
    /// # Panics
    ///
    /// Panics without a secret, see [`OpenDam::with_secret`].
    pub fn fetch_url(&self, request: &FetchRequest, transformation: &str, extension: Option<&str>) -> String {
        self.signed(&fetch_subject(transformation, &request.encode(), extension), None)
    }

    /// The signature of a path's [subject](MediaPath::subject).
    ///
    /// # Panics
    ///
    /// Panics without a secret, see [`OpenDam::with_secret`].
    pub fn sign(&self, subject: &str, expires: Option<i64>) -> String {
        let secret = self.secret.as_deref().expect("signing needs OpenDam::with_secret");
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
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

    /// Whether a path carries a signature that matches it and hasn't expired at `now`, a Unix
    /// timestamp.
    ///
    /// # Panics
    ///
    /// Panics without a secret, see [`OpenDam::with_secret`].
    pub fn verify(&self, path: &MediaPath, expires: Option<i64>, now: i64) -> bool {
        let Some(signature) = path.signature.as_deref() else {
            return false;
        };
        if expires.is_some_and(|expires| expires < now) {
            return false;
        }

        let expected = self.sign(&path.subject(), expires);
        expected.len() == signature.len()
            && expected
                .bytes()
                .zip(signature.bytes())
                .fold(0u8, |difference, (a, b)| difference | (a ^ b))
                == 0
    }

    fn signed(&self, subject: &str, expires: Option<i64>) -> String {
        let url = format!("{}/s--{}--/{subject}", self.media(), self.sign(subject, expires));

        match expires {
            Some(expires) => format!("{url}?expires={expires}"),
            None => url,
        }
    }

    fn media(&self) -> String {
        format!("{}/media", self.url)
    }
}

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
    /// Splits the part of a delivery URL after `/media/`.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::Source;

    fn asset(public_id: &str, extension: &str) -> MediaTarget {
        MediaTarget::Asset {
            public_id: public_id.to_owned(),
            extension: Some(extension.to_owned()),
        }
    }

    fn dam() -> OpenDam {
        OpenDam::new("https://dam.example.com/").with_secret("secret")
    }

    /// The path of a URL that `dam()` built, after `/media/` and before any query.
    fn path_of(url: &str) -> MediaPath {
        let path = url.strip_prefix("https://dam.example.com/media/").unwrap();
        MediaPath::parse(path.split('?').next().unwrap()).unwrap()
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

    #[test]
    fn it_builds_unsigned_asset_urls() {
        let dam = OpenDam::new("https://dam.example.com/");

        assert_eq!(
            dam.image_url("hero-ab12cd", "jpg", ""),
            "https://dam.example.com/media/hero-ab12cd.jpg"
        );
        assert_eq!(
            dam.image_url("hero-ab12cd", "webp", "t_card/e_grayscale"),
            "https://dam.example.com/media/t_card/e_grayscale/hero-ab12cd.webp"
        );
    }

    #[test]
    fn signatures_are_an_hmac_of_the_path_and_its_expiry() {
        assert_eq!(
            dam().signed_image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300", None),
            "https://dam.example.com/media/s--I9bFP1iCl7XGmSIP--/c_fill,w_400,h_300/hero-ab12cd.jpg"
        );
        assert_eq!(
            dam().signed_image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300", Some(1_700_000_000)),
            "https://dam.example.com/media/s--33TFzR9uufeD_9bf--/c_fill,w_400,h_300/hero-ab12cd.jpg?expires=1700000000"
        );
    }

    #[test]
    fn signed_urls_verify_until_they_expire() {
        let url = dam().signed_image_url("hero-ab12cd", "jpg", "w_100", Some(2_000));
        let path = path_of(&url);

        assert!(dam().verify(&path, Some(2_000), 1_000));
        assert!(!dam().verify(&path, Some(2_000), 3_000));
        assert!(!dam().verify(&path, Some(2_001), 1_000));
        assert!(!dam().verify(&path, None, 1_000));
        assert!(
            !OpenDam::new("https://dam.example.com")
                .with_secret("other")
                .verify(&path, Some(2_000), 1_000)
        );
    }

    #[test]
    fn tampered_or_unsigned_paths_dont_verify() {
        let url = dam().signed_image_url("hero-ab12cd", "jpg", "w_100", None);
        let tampered = url.replace("w_100", "w_200");

        assert!(dam().verify(&path_of(&url), None, 0));
        assert!(!dam().verify(&path_of(&tampered), None, 0));
        assert!(!dam().verify(&MediaPath::parse("w_100/hero-ab12cd.jpg").unwrap(), None, 0));
    }

    #[test]
    fn fetch_urls_are_always_signed() {
        let request = FetchRequest {
            organization: 1,
            source: Source::Url {
                url: "https://example.com/a.jpg".to_owned(),
            },
        };

        let url = dam().fetch_url(&request, "w_100", Some("webp"));
        let path = path_of(&url);

        assert!(url.ends_with(&format!("/fetch/w_100/{}.webp", request.encode())));
        assert!(dam().verify(&path, None, 0));
        assert_eq!(
            path.target,
            MediaTarget::Fetch {
                source: request.encode(),
                extension: Some("webp".to_owned()),
            }
        );
    }

    #[test]
    fn debug_output_hides_the_secret() {
        let debug = format!("{:?}", OpenDam::new("https://dam.example.com").with_secret("hunter2"));

        assert!(!debug.contains("hunter2"));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    #[should_panic(expected = "signing needs OpenDam::with_secret")]
    fn signing_without_a_secret_panics() {
        OpenDam::new("https://dam.example.com").signed_image_url("hero", "jpg", "", None);
    }
}
