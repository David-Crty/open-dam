//! Reads the sources Dynamic Image Transformation fetches from, described by the SDK's
//! [`FetchRequest`], while keeping URL sources off the server's own network.

use std::net::{IpAddr, SocketAddr};

use laravel::config::filesystems::{LocalDisk, S3Disk};
use laravel::errors::Status;
use laravel::http::client::{self, reqwest};
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use open_dam_sdk::fetch::web_url;
use open_dam_sdk::{FetchRequest, Source};

use crate::models::{InstanceSettings, OrganizationSettings, StorageLocation};

#[derive(Debug, thiserror::Error, Status)]
pub enum FetchError {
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

/// Checks that a URL source points at a public address, so the page explains a refusal up front
/// rather than showing a broken image. Fetching checks again, since DNS answers can change.
pub async fn ensure_reachable(source: &Source) -> laravel::Result<()> {
    if let Source::Url { url } = source {
        let url = web_url(url)?;
        let allow_private = InstanceSettings::current().await?.dynamic_allow_private_urls;
        public_addresses(&url, allow_private).await?;
    }

    Ok(())
}

/// Reads the source image, up to the upload size limit. A storage location is only read for
/// the organization it belongs to.
pub async fn fetch(request: &FetchRequest) -> laravel::Result<Vec<u8>> {
    let organization = request.organization;
    request.source.check()?;
    let instance = InstanceSettings::current().await?;
    let settings = OrganizationSettings::of(organization).await?;
    let limit = settings.max_upload_bytes();

    let read = match &request.source {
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

/// Downloads a public URL, connecting only to the public addresses it was checked against, in turn,
/// and never following redirects, so a URL can't reach the server's own network.
async fn download(raw: &str, limit: u64, limit_mb: u64, allow_private: bool) -> laravel::Result<Vec<u8>> {
    let url = web_url(raw)?;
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
