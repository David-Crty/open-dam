use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Folder, Organization, OrganizationSettings, Owned, StorageLocation, User, Visibility};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    Image,
    Video,
    Audio,
    Document,
    Other,
}

impl AssetKind {
    pub fn from_mime(mime: &str) -> Self {
        match mime.split('/').next().unwrap_or_default() {
            "image" => AssetKind::Image,
            "video" => AssetKind::Video,
            "audio" => AssetKind::Audio,
            "text" => AssetKind::Document,
            _ if mime == "application/pdf" || mime.contains("officedocument") || mime.contains("msword") => {
                AssetKind::Document
            }
            _ => AssetKind::Other,
        }
    }
}

#[model]
pub struct Asset {
    pub id: u64,
    pub organization_id: u64,
    pub public_id: String,
    pub folder_id: Option<u64>,
    pub storage_location_id: u64,
    pub uploaded_by: Option<u64>,
    #[serde(skip)]
    pub path: String,
    pub filename: String,
    pub title: String,
    pub alt_text: Option<String>,
    pub description: Option<String>,
    #[default]
    pub tags: Json<Vec<String>>,
    pub kind: AssetKind,
    pub mime_type: String,
    pub extension: String,
    pub size: u64,
    pub checksum: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub dominant_color: Option<String>,
    #[default]
    pub metadata: serde_json::Value,
    pub analyzed_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    /// Where the asset lived, as "Parent / Child", when that folder was deleted; restoring puts it at the root.
    pub deleted_folder_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub folder: BelongsTo<Option<Folder>>,
    #[belongs_to]
    pub storage_location: BelongsTo<StorageLocation>,
    #[belongs_to(foreign_key = "uploaded_by")]
    pub uploader: BelongsTo<Option<User>>,
}

/// The raster formats the image pipeline can decode and transform.
const TRANSFORMABLE_EXTENSIONS: [&str; 8] = ["jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff"];

impl Asset {
    pub fn is_active() -> Condition {
        Asset::deleted_at.is_null()
    }

    pub fn is_trashed() -> Condition {
        Asset::deleted_at.is_not_null()
    }

    pub fn is_transformable(&self) -> bool {
        TRANSFORMABLE_EXTENSIONS.contains(&self.extension.as_str())
    }

    /// Finds an asset that hasn't been trashed by its public ID.
    pub async fn find_public(public_id: &str) -> laravel::Result<Option<Asset>> {
        Asset::query()
            .filter(Asset::public_id.eq(public_id) & Asset::is_active())
            .first()
            .await
    }

    /// Whether the asset is delivered publicly, which follows its folder or, at the root, the default.
    pub async fn visibility(&self) -> laravel::Result<Visibility> {
        let folder = match self.folder_id {
            Some(folder_id) => Folder::find(folder_id).await?,
            None => None,
        };

        Ok(match folder {
            Some(folder) => folder.visibility,
            None => OrganizationSettings::of(self.organization_id).await?.default_visibility,
        })
    }

    pub async fn location(&self) -> laravel::Result<StorageLocation> {
        StorageLocation::find_or_fail(self.storage_location_id).await
    }

    /// The asset's file name without its extension, used to name downloads of variants.
    pub fn stem(&self) -> &str {
        self.filename
            .rsplit_once('.')
            .map_or(self.filename.as_str(), |(stem, _)| stem)
    }
}

impl Owned for Asset {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(Asset)]
pub struct AssetFactory;

impl AssetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Asset> {
        let slug = fake.slug();
        let checksum = format!("{:0>64}", fake.alphanumeric(16).to_lowercase());

        create!(Asset {
            organization_id: Organization::DEFAULT_ID,
            public_id: format!("{slug}-{}", fake.alphanumeric(6).to_lowercase()),
            storage_location: StorageLocation::factory(),
            path: format!("originals/{}/{checksum}.jpg", &checksum[..2]),
            filename: format!("{slug}.jpg"),
            title: fake.sentence(),
            kind: AssetKind::Image,
            mime_type: "image/jpeg",
            extension: "jpg",
            size: 1024u64,
            checksum: &checksum,
            width: 640u32,
            height: 480u32,
        })
    }

    pub fn in_folder(self, folder: &Folder) -> Self {
        let folder_id = folder.id;
        self.state(move |asset, _| asset.folder_id(folder_id))
    }

    pub fn on(self, location: &StorageLocation) -> Self {
        let location_id = location.id;
        self.state(move |asset, _| asset.storage_location_id(location_id))
    }

    pub fn trashed(self) -> Self {
        self.state(|asset, _| asset.deleted_at(laravel::now()))
    }

    pub fn tagged(self, tags: &[&str]) -> Self {
        let tags: Vec<String> = tags.iter().map(|tag| (*tag).to_owned()).collect();
        self.state(move |asset, _| asset.tags(Json(tags.clone())))
    }
}
