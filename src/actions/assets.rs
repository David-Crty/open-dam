use std::io::Read;
use std::path::PathBuf;

use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use sha2::{Digest, Sha256};

use crate::jobs::AnalyzeAsset;
use crate::models::{Asset, AssetKind, Derivative, Folder, Organization, OrganizationSettings, StorageLocation, User};

/// Stores an uploaded file as a new asset in a folder (or the root) and queues its analysis.
///
/// Originals are stored by content hash, so uploading the same file twice keeps one copy.
pub async fn upload(
    file: &UploadedFile,
    folder: Option<&Folder>,
    uploader: &User,
    location: &StorageLocation,
) -> laravel::Result<Asset> {
    let settings = OrganizationSettings::of(location.organization_id).await?;
    if file.size() > settings.max_upload_bytes() {
        invalid!(file => format!("The file may not be larger than {} MB.", settings.max_upload_mb));
    }

    let checksum = checksum(file.path().to_path_buf()).await?;
    let (mime_type, extension) = detect_type(file);
    let (directory, name) = original_path(&checksum, &extension);

    let disk = location.disk()?;
    if disk.missing(&format!("{directory}/{name}")).await? {
        disk.put_file_as(&directory, file, &name).await?;
    }

    let original = Original {
        filename: match file.client_name() {
            "" => "upload",
            name => name,
        },
        path: format!("{directory}/{name}"),
        mime_type: &mime_type,
        extension: &extension,
        size: file.size(),
        checksum: &checksum,
    };
    record(original, folder, uploader, location).await
}

/// Stores an image held in memory, such as the demo seeder's, the way [`upload`] stores a file.
pub async fn import(
    image: &[u8],
    filename: &str,
    folder: Option<&Folder>,
    uploader: &User,
    location: &StorageLocation,
) -> laravel::Result<Asset> {
    let format = image::guess_format(image)?;
    let checksum = hex::encode(Sha256::digest(image));
    let extension = normalize_extension(format.extensions_str()[0]);
    let (directory, name) = original_path(&checksum, &extension);
    let path = format!("{directory}/{name}");

    let disk = location.disk()?;
    if disk.missing(&path).await? {
        disk.put(&path, image).await?;
    }

    let original = Original {
        filename,
        path,
        mime_type: format.to_mime_type(),
        extension: &extension,
        size: image.len() as u64,
        checksum: &checksum,
    };
    record(original, folder, uploader, location).await
}

struct Original<'a> {
    filename: &'a str,
    path: String,
    mime_type: &'a str,
    extension: &'a str,
    size: u64,
    checksum: &'a str,
}

fn original_path(checksum: &str, extension: &str) -> (String, String) {
    (
        format!("originals/{}", &checksum[..2]),
        format!("{checksum}.{extension}"),
    )
}

async fn record(
    original: Original<'_>,
    folder: Option<&Folder>,
    uploader: &User,
    location: &StorageLocation,
) -> laravel::Result<Asset> {
    let asset = create!(Asset {
        organization_id: location.organization_id,
        public_id: public_id_for(original.filename),
        folder_id: folder.map(|folder| folder.id),
        storage_location_id: location.id,
        uploaded_by: uploader.id,
        path: original.path,
        title: title_for(original.filename),
        filename: original.filename,
        kind: AssetKind::from_mime(original.mime_type),
        mime_type: original.mime_type,
        extension: original.extension,
        size: original.size,
        checksum: original.checksum,
    })
    .await?;

    AnalyzeAsset { asset_id: asset.id }.dispatch().await?;

    Ok(asset)
}

pub async fn trash(asset: &mut Asset) -> laravel::Result<()> {
    update!(asset {
        deleted_at: laravel::now()
    })
    .await?;
    Ok(())
}

/// Brings an asset back from the trash, returning the path of its deleted folder when it lands at
/// the root instead.
pub async fn restore(asset: &mut Asset) -> laravel::Result<Option<String>> {
    let deleted_folder = asset.deleted_folder_path.clone();
    asset
        .update()
        .deleted_at(None::<laravel::time::Timestamp>)
        .deleted_folder_path(None::<String>)
        .await?;

    Ok(deleted_folder)
}

/// Deletes an asset for good, with its renditions and, unless another asset shares it, its file.
pub async fn purge(asset: Asset) -> laravel::Result<()> {
    let disk = asset.location().await?.disk()?;

    for derivative in Derivative::query()
        .filter(Derivative::asset_id.eq(asset.id))
        .get()
        .await?
    {
        disk.delete(&derivative.path).await?;
    }
    disk.delete_directory(&format!("derived/{}", asset.id)).await?;

    let shared = Asset::query()
        .filter(Asset::id.ne(asset.id))
        .filter(Asset::storage_location_id.eq(asset.storage_location_id))
        .filter(Asset::path.eq(&asset.path))
        .exists()
        .await?;
    if !shared {
        disk.delete(&asset.path).await?;
    }

    asset.delete().await?;

    Ok(())
}

/// Purges assets that have been in the trash longer than their organization's retention period.
pub async fn purge_expired_trash() -> laravel::Result<usize> {
    let mut count = 0;
    for organization in Organization::query().filter(Organization::is_active()).get().await? {
        let retention = i64::from(organization.settings.trash_retention_days);
        let cutoff = laravel::now().timestamp() - (retention * 24).hours();
        let expired = Asset::query()
            .filter(Asset::organization_id.eq(organization.id) & Asset::deleted_at.lt(cutoff))
            .get()
            .await?;
        count += expired.len();

        for asset in expired {
            purge(asset).await?;
        }
    }

    Ok(count)
}

async fn checksum(path: PathBuf) -> laravel::Result<String> {
    let digest = tokio::task::spawn_blocking(move || -> std::io::Result<String> {
        let mut file = std::fs::File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; 64 * 1024];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Ok(hex::encode(hasher.finalize()))
    })
    .await??;

    Ok(digest)
}

/// The file's type from its contents, falling back to its name for text formats.
fn detect_type(file: &UploadedFile) -> (String, String) {
    if let (Some(mime), Some(extension)) = (file.content_type(), file.extension()) {
        return (mime.to_owned(), normalize_extension(extension));
    }

    let extension = file
        .client_extension()
        .map(normalize_extension)
        .filter(|extension| !extension.is_empty() && extension.len() <= 10)
        .unwrap_or_else(|| "bin".to_owned());
    let mime = match extension.as_str() {
        "svg" => "image/svg+xml",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "md" => "text/markdown",
        "json" => "application/json",
        "xml" => "application/xml",
        _ => "application/octet-stream",
    };

    (mime.to_owned(), extension)
}

fn normalize_extension(extension: &str) -> String {
    let extension: String = extension
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase();

    match extension.as_str() {
        "jpeg" => "jpg".to_owned(),
        _ => extension,
    }
}

fn stem(filename: &str) -> &str {
    filename.rsplit_once('.').map_or(filename, |(stem, _)| stem)
}

/// A readable, unguessable public ID such as `summer-campaign-x7k2p9`.
fn public_id_for(filename: &str) -> String {
    let mut slug: String = stem(filename).ascii().slug().chars().take(48).collect();
    slug = slug.trim_matches('-').to_owned();
    if slug.is_empty() {
        slug = "asset".to_owned();
    }

    format!("{slug}-{}", laravel::str::random(8).to_ascii_lowercase())
}

fn title_for(filename: &str) -> String {
    let title = stem(filename).replace(['-', '_'], " ");
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");

    if title.is_empty() { filename.to_owned() } else { title }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_come_from_file_names() {
        assert_eq!(
            title_for("summer_campaign-hero.final.jpg"),
            "summer campaign hero.final"
        );
        assert_eq!(title_for(".jpg"), ".jpg");
    }

    #[test]
    fn extensions_are_normalized() {
        assert_eq!(normalize_extension("JPEG"), "jpg");
        assert_eq!(normalize_extension("t.x;t"), "txt");
    }
}
