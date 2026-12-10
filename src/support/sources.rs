//! Where Dynamic Image Transformation fetches an image from: one of the organization's storage
//! locations, any S3 bucket the server can read, a public URL, or a file under the local source
//! directory. A fetch URL carries the source as
//! base64url JSON, such as `{"organization":1,"type":"s3","bucket":"photos","key":"a/b.jpg"}`.

use std::net::{IpAddr, SocketAddr};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::config::filesystems::{LocalDisk, S3Disk};
use laravel::errors::Status;
use laravel::http::client::{self, reqwest};
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde::{Deserialize, Serialize};

use crate::models::{InstanceSettings, OrganizationSettings, StorageLocation};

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

#[derive(Debug, thiserror::Error, Status)]
pub enum FetchError {
    #[error("{0}")]
    #[status(422)]
    Invalid(&'static str),
    #[error(
        "Only public addresses can be fetched, so localhost and private networks are refused. \
         Use an S3 or local source for those images."
    )]
    #[status(403)]
    PrivateAddress,
    #[error("The URL's host doesn't resolve.")]
    #[status(422)]
    UnknownHost,
    #[error("The source image doesn't exist or can't be read.")]
    #[status(404)]
    Unreadable,
    #[error("The source answered with status {0}.")]
    #[status(502)]
    Upstream(u16),
    #[error("The source image is larger than {0} MB.")]
    #[status(413)]
    TooLarge(u64),
}

impl FetchRequest {
    pub fn encode(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.to_json())
    }

    pub fn decode(segment: &str) -> Option<Self> {
        let json = URL_SAFE_NO_PAD.decode(segment).ok()?;
        serde_json::from_slice(&json).ok()
    }

    pub async fn fetch(&self) -> laravel::Result<Vec<u8>> {
        self.source.fetch(self.organization).await
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a fetch request serializes")
    }
}

impl Source {
    /// Checks what can be checked without fetching, so URLs are only signed for sources that could work.
    pub fn check(&self) -> Result<(), FetchError> {
        match self {
            Source::S3 {
                bucket, key, endpoint, ..
            } => {
                let valid_bucket = (3..=63).contains(&bucket.len())
                    && bucket
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.');
                if !valid_bucket {
                    return Err(FetchError::Invalid("That isn't a valid S3 bucket name."));
                }
                if key.is_empty() || key.starts_with('/') {
                    return Err(FetchError::Invalid(
                        "The key is the object's path, without a leading /.",
                    ));
                }
                if let Some(endpoint) = endpoint {
                    web_url(endpoint).ok_or(FetchError::Invalid("The endpoint must be an http or https URL."))?;
                }
            }
            Source::Url { url } => {
                source_url(url)?;
            }
            Source::Local { path } | Source::Storage { path, .. } => {
                let safe = path.split('/').all(|segment| !matches!(segment, "" | "." | ".."));
                if !safe {
                    return Err(FetchError::Invalid(
                        "The path is relative, without empty, \".\", or \"..\" segments.",
                    ));
                }
            }
        }

        Ok(())
    }

    /// Checks that a URL source points at a public address, so the page explains a refusal up front
    /// rather than showing a broken image. Fetching checks again, since DNS answers can change.
    pub async fn ensure_reachable(&self) -> laravel::Result<()> {
        if let Source::Url { url } = self {
            let url = source_url(url)?;
            let allow_private = InstanceSettings::current().await?.dynamic_allow_private_urls;
            public_addresses(&url, allow_private).await?;
        }

        Ok(())
    }

    /// The extension the source's name ends with, if any, such as `jpg` for `photos/beach.JPG`.
    pub fn extension(&self) -> Option<String> {
        let name = match self {
            Source::S3 { key, .. } => key.clone(),
            Source::Url { url } => web_url(url)?.path().rsplit('/').next()?.to_owned(),
            Source::Local { path } | Source::Storage { path, .. } => path.clone(),
        };
        let (_, extension) = name.rsplit_once('.')?;

        Some(extension.to_ascii_lowercase())
    }

    /// Reads the source image, up to the upload size limit. A storage location is only read for
    /// the organization it belongs to.
    pub async fn fetch(&self, organization: u64) -> laravel::Result<Vec<u8>> {
        self.check()?;
        let instance = InstanceSettings::current().await?;
        let settings = OrganizationSettings::of(organization).await?;
        let limit = settings.max_upload_bytes();

        let read = match self {
            Source::Storage { location, path } => {
                let location = StorageLocation::query()
                    .filter(StorageLocation::id.eq(*location) & StorageLocation::organization_id.eq(organization))
                    .first()
                    .await?
                    .ok_or(FetchError::Unreadable)?;
                location.disk()?.get_with_limit(path, limit).await
            }
            Source::S3 {
                bucket,
                key,
                region,
                endpoint,
            } => {
                let mut disk = S3Disk::new(bucket.clone(), region.clone().unwrap_or_else(|| "us-east-1".to_owned()));
                if let Some(endpoint) = endpoint {
                    disk = disk.endpoint(endpoint.clone()).path_style();
                }
                storage::build(disk)?.get_with_limit(key, limit).await
            }
            Source::Local { path } => {
                storage::build(LocalDisk::new(instance.dynamic_local_root))?
                    .get_with_limit(path, limit)
                    .await
            }
            Source::Url { url } => {
                return download(url, limit, settings.max_upload_mb, instance.dynamic_allow_private_urls).await;
            }
        };

        read.map(|bytes| bytes.to_vec()).map_err(|error| {
            tracing::info!(%error, "a dynamic image source couldn't be read");
            FetchError::Unreadable.into()
        })
    }
}

/// Downloads a public URL, connecting only to the public addresses it was checked against, in turn,
/// and never following redirects, so a URL can't reach the server's own network.
async fn download(raw: &str, limit: u64, limit_mb: u64, allow_private: bool) -> laravel::Result<Vec<u8>> {
    let url = source_url(raw)?;
    let (domain, addresses) = public_addresses(&url, allow_private).await?;
    let response = client::get(url.as_str())
        .timeout(20.seconds())
        .configure_transport(move |transport| {
            let transport = transport.redirect(reqwest::redirect::Policy::none());
            match &domain {
                Some(domain) => transport.resolve_to_addrs(domain, &addresses),
                None => transport,
            }
        })
        .stream()
        .await
        .map_err(|error| {
            tracing::info!(%error, url = raw, "a dynamic image URL couldn't be fetched");
            FetchError::Unreadable
        })?;
    if !response.successful() {
        return Err(FetchError::Upstream(response.status().as_u16()).into());
    }

    let mut bytes = Vec::new();
    let mut chunks = response.chunks();
    while let Some(chunk) = chunks.try_next().await.map_err(|_| FetchError::Unreadable)? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() as u64 > limit {
            return Err(FetchError::TooLarge(limit_mb).into());
        }
    }

    Ok(bytes)
}

/// Resolves a URL's host to the public addresses to connect to, with the domain to pin them to.
/// With `allow_private`, the instance setting for development, private addresses are accepted too.
async fn public_addresses(
    url: &reqwest::Url,
    allow_private: bool,
) -> Result<(Option<String>, Vec<SocketAddr>), FetchError> {
    let host = url.host_str().unwrap_or_default().to_owned();
    let port = url.port_or_known_default().unwrap_or(443);
    let literal = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .ok();

    let addresses: Vec<SocketAddr> = match literal {
        Some(ip) => vec![SocketAddr::new(ip, port)],
        None => tokio::net::lookup_host((host.as_str(), port))
            .await
            .map_err(|_| FetchError::UnknownHost)?
            .collect(),
    };
    if addresses.is_empty() {
        return Err(FetchError::UnknownHost);
    }
    if !allow_private && addresses.iter().any(|address| !is_public(address.ip())) {
        return Err(FetchError::PrivateAddress);
    }

    Ok((literal.is_none().then_some(host), addresses))
}

fn source_url(raw: &str) -> Result<reqwest::Url, FetchError> {
    web_url(raw).ok_or(FetchError::Invalid("The URL must be an http or https address."))
}

fn web_url(raw: &str) -> Option<reqwest::Url> {
    let url = reqwest::Url::parse(raw).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host().is_some() && url.username().is_empty()).then_some(url)
}

/// Whether an address is on the public internet, rather than private, loopback, or link-local.
fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [first, second, ..] = ip.octets();
            let shared = first == 100 && (second & 0xc0) == 64;
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
                || ip.is_multicast()
                || first == 0
                || shared)
        }
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => is_public(mapped.into()),
            None => {
                let first = ip.segments()[0];
                !(ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || (first & 0xfe00) == 0xfc00
                    || (first & 0xffc0) == 0xfe80)
            }
        },
    }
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
        let s3 = |bucket: &str, key: &str| Source::S3 {
            bucket: bucket.to_owned(),
            key: key.to_owned(),
            region: None,
            endpoint: None,
        };
        assert!(s3("my-bucket", "a.jpg").check().is_ok());
        assert!(s3("My_Bucket", "a.jpg").check().is_err());
        assert!(s3("my-bucket", "/a.jpg").check().is_err());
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

    #[test]
    fn only_public_addresses_are_fetched() {
        for private in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(!is_public(private.parse().unwrap()), "{private} should be private");
        }
        for public in ["93.184.216.34", "203.0.113.10", "2606:4700::1111"] {
            assert!(is_public(public.parse().unwrap()), "{public} should be public");
        }
    }
}
