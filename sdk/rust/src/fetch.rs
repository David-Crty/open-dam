//! Where Dynamic Image Transformation fetches an image from: one of the organization's storage
//! locations, any S3 bucket the server can read, a public URL, or a file under the instance's local
//! source directory. A fetch URL carries the source as base64url JSON, such as
//! `{"organization":1,"type":"s3","bucket":"photos","key":"a/b.jpg"}`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    /// A file in one of the organization's storage locations, read with its saved connection.
    Storage {
        location: u64,
        path: String,
    },
    S3 {
        bucket: String,
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        region: Option<String>,
        /// For S3-compatible services such as R2, MinIO, or RustFS, reached with path-style URLs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        endpoint: Option<String>,
    },
    Url {
        url: String,
    },
    Local {
        path: String,
    },
}

/// What a fetch URL encodes: the source, and the organization whose storage and presets apply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchRequest {
    pub organization: u64,
    #[serde(flatten)]
    pub source: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct InvalidSource(pub &'static str);

impl FetchRequest {
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.to_json())
    }

    pub fn decode(segment: &str) -> Option<Self> {
        let json = URL_SAFE_NO_PAD.decode(segment).ok()?;
        serde_json::from_slice(&json).ok()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a fetch request serializes")
    }
}

impl Source {
    /// Checks what can be checked without fetching, so URLs are only signed for sources that could work.
    pub fn check(&self) -> Result<(), InvalidSource> {
        match self {
            Source::S3 {
                bucket, key, endpoint, ..
            } => {
                let valid_bucket = (3..=63).contains(&bucket.len())
                    && bucket
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.');
                if !valid_bucket {
                    return Err(InvalidSource("That isn't a valid S3 bucket name."));
                }
                if key.is_empty() || key.starts_with('/') {
                    return Err(InvalidSource("The key is the object's path, without a leading /."));
                }
                if let Some(endpoint) = endpoint {
                    web_url(endpoint).map_err(|_| InvalidSource("The endpoint must be an http or https URL."))?;
                }
            }
            Source::Url { url } => {
                web_url(url)?;
            }
            Source::Local { path } | Source::Storage { path, .. } => {
                let safe = path.split('/').all(|segment| !matches!(segment, "" | "." | ".."));
                if !safe {
                    return Err(InvalidSource(
                        "The path is relative, without empty, \".\", or \"..\" segments.",
                    ));
                }
            }
        }

        Ok(())
    }

    /// The extension the source's name ends with, if any, such as `jpg` for `photos/beach.JPG`.
    pub fn extension(&self) -> Option<String> {
        let name = match self {
            Source::S3 { key, .. } => key.clone(),
            Source::Url { url } => web_url(url).ok()?.path().rsplit('/').next()?.to_owned(),
            Source::Local { path } | Source::Storage { path, .. } => path.clone(),
        };
        let (_, extension) = name.rsplit_once('.')?;

        Some(extension.to_ascii_lowercase())
    }
}

/// Parses the only kind of URL a source may name: http or https, with a host and no credentials.
pub fn web_url(raw: &str) -> Result<Url, InvalidSource> {
    Url::parse(raw)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https") && url.host().is_some() && url.username().is_empty())
        .ok_or(InvalidSource("The URL must be an http or https address."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fetch_request_round_trips_through_its_url_segment() {
        let request = FetchRequest {
            organization: 7,
            source: Source::S3 {
                bucket: "photos".to_owned(),
                key: "summer/beach.jpg".to_owned(),
                region: Some("eu-west-1".to_owned()),
                endpoint: None,
            },
        };

        assert_eq!(
            request.to_json(),
            r#"{"organization":7,"type":"s3","bucket":"photos","key":"summer/beach.jpg","region":"eu-west-1"}"#
        );
        assert!(!request.encode().contains(['/', '+', '=', '.']));
        assert_eq!(FetchRequest::decode(&request.encode()), Some(request));
        assert_eq!(FetchRequest::decode("not base64 json"), None);
    }

    #[test]
    fn sources_are_checked_before_urls_are_signed() {
        let url = |url: &str| Source::Url { url: url.to_owned() };
        let local = |path: &str| Source::Local { path: path.to_owned() };

        assert!(url("https://example.com/a.jpg").check().is_ok());
        assert!(url("ftp://example.com/a.jpg").check().is_err());
        assert!(url("https://user:secret@example.com/a.jpg").check().is_err());
        assert!(local("products/shoe.png").check().is_ok());
        let storage = Source::Storage {
            location: 3,
            path: "../originals/a.png".to_owned(),
        };
        assert!(storage.check().is_err());
        for path in ["../.env", "/etc/passwd", "a//b.png", "a/./b.png"] {
            assert!(local(path).check().is_err(), "{path} should be refused");
        }
        let s3 = |bucket: &str, key: &str, endpoint: Option<&str>| Source::S3 {
            bucket: bucket.to_owned(),
            key: key.to_owned(),
            region: None,
            endpoint: endpoint.map(str::to_owned),
        };
        assert!(s3("my-bucket", "a.jpg", None).check().is_ok());
        assert!(s3("My_Bucket", "a.jpg", None).check().is_err());
        assert!(s3("my-bucket", "/a.jpg", None).check().is_err());
        assert!(s3("my-bucket", "a.jpg", Some("http://minio:9000")).check().is_ok());
        assert!(s3("my-bucket", "a.jpg", Some("minio:9000")).check().is_err());
    }

    #[test]
    fn the_extension_comes_from_the_name() {
        let url = Source::Url {
            url: "https://cdn.example.com/img/Hero.PNG?v=2".to_owned(),
        };

        assert_eq!(url.extension().as_deref(), Some("png"));
        assert_eq!(
            Source::Local {
                path: "README".to_owned()
            }
            .extension(),
            None
        );
    }
}
