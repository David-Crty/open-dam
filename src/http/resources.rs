//! The JSON shapes the pages and the API send for assets, with their delivery URLs, for presets,
//! and for share links.

use std::collections::{BTreeSet, HashMap};

use laravel::time::Timestamp;
use open_dam_sdk::transformation::{Step, Transformation};
use serde::Serialize;

use crate::actions::derivatives::THUMBNAIL;
use crate::models::{Asset, AssetKind, Folder, OrganizationSettings, Preset, ShareLink, Visibility};
use crate::support::delivery::MediaUrls;

/// The transformation for large previews on detail and share pages.
pub const PREVIEW: &str = "c_limit,w_1600,h_1600,f_auto";

#[derive(Debug, Serialize)]
pub struct AssetResource {
    pub id: u64,
    pub public_id: String,
    pub title: String,
    pub filename: String,
    pub alt_text: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub kind: AssetKind,
    pub mime_type: String,
    pub extension: String,
    pub size: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub dominant_color: Option<String>,
    pub folder_id: Option<u64>,
    pub uploaded_by: Option<u64>,
    pub visibility: Visibility,
    pub transformable: bool,
    pub analyzed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub deleted_folder_path: Option<String>,
    pub urls: AssetUrls,
}

#[derive(Debug, Serialize)]
pub struct AssetUrls {
    pub original: String,
    pub thumbnail: Option<String>,
    pub preview: Option<String>,
}

impl AssetResource {
    pub fn new(asset: Asset, visibility: Visibility, urls: &MediaUrls) -> Self {
        let transformable = asset.is_transformable();
        let original = urls.asset(&asset.public_id, &asset.extension, "", visibility);
        let variant = |transformation: &str| {
            if transformable {
                Some(urls.asset(&asset.public_id, &asset.extension, transformation, visibility))
            } else if asset.kind == AssetKind::Image {
                Some(original.clone())
            } else {
                None
            }
        };

        Self {
            urls: AssetUrls {
                thumbnail: variant(THUMBNAIL),
                preview: variant(PREVIEW),
                original: original.clone(),
            },
            id: asset.id,
            public_id: asset.public_id,
            title: asset.title,
            filename: asset.filename,
            alt_text: asset.alt_text,
            description: asset.description,
            tags: asset.tags.0,
            kind: asset.kind,
            mime_type: asset.mime_type,
            extension: asset.extension,
            size: asset.size,
            width: asset.width,
            height: asset.height,
            dominant_color: asset.dominant_color,
            folder_id: asset.folder_id,
            uploaded_by: asset.uploaded_by,
            visibility,
            transformable,
            analyzed: asset.analyzed_at.is_some(),
            created_at: asset.created_at,
            updated_at: asset.updated_at,
            deleted_at: asset.deleted_at,
            deleted_folder_path: asset.deleted_folder_path,
        }
    }

    pub async fn one(asset: Asset) -> laravel::Result<Self> {
        let visibility = asset.visibility().await?;
        let urls = MediaUrls::of(asset.organization_id).await?;

        Ok(Self::new(asset, visibility, &urls))
    }

    pub async fn many(assets: Vec<Asset>) -> laravel::Result<Vec<Self>> {
        let resources = AssetResources::of(&assets).await?;

        Ok(assets.into_iter().map(|asset| resources.make(asset)).collect())
    }
}

/// Builds resources for a set of assets, with their folders' visibility looked up in one query.
pub struct AssetResources {
    folders: HashMap<u64, Visibility>,
    settings: HashMap<u64, OrganizationSettings>,
    urls: HashMap<u64, MediaUrls>,
}

impl AssetResources {
    pub async fn of(assets: &[Asset]) -> laravel::Result<Self> {
        let folder_ids: Vec<u64> = assets.iter().filter_map(|asset| asset.folder_id).collect();
        let folders = Folder::find_many(folder_ids)
            .await?
            .into_iter()
            .map(|folder| (folder.id, folder.visibility))
            .collect();
        let organization_ids: BTreeSet<u64> = assets.iter().map(|asset| asset.organization_id).collect();
        let mut settings = HashMap::new();
        let mut urls = HashMap::new();
        for id in organization_ids {
            settings.insert(id, OrganizationSettings::of(id).await?);
            urls.insert(id, MediaUrls::of(id).await?);
        }

        Ok(Self {
            folders,
            settings,
            urls,
        })
    }

    /// The resource for one of the assets this was built for.
    pub fn make(&self, asset: Asset) -> AssetResource {
        let settings = &self.settings[&asset.organization_id];
        let urls = &self.urls[&asset.organization_id];
        let visibility = asset
            .folder_id
            .and_then(|id| self.folders.get(&id).copied())
            .unwrap_or(settings.default_visibility);

        AssetResource::new(asset, visibility, urls)
    }
}

/// A preset with its transformation broken into steps, for the transformation editor.
#[derive(Debug, Serialize)]
pub struct PresetResource {
    #[serde(flatten)]
    pub preset: Preset,
    pub steps: Vec<Step>,
}

impl PresetResource {
    pub fn new(preset: Preset) -> Self {
        let steps = Transformation::parse(&preset.transformation)
            .map(|parsed| parsed.steps)
            .unwrap_or_default();

        Self { preset, steps }
    }
}

/// A share link as its page lists it: what it opens, with a thumbnail, and how it's doing.
#[derive(Debug, Serialize)]
pub struct ShareLinkResource {
    pub id: u64,
    pub name: String,
    pub url: String,
    /// The asset's title or the folder's name.
    pub target: Option<String>,
    pub target_type: &'static str,
    pub asset_id: Option<u64>,
    pub folder_id: Option<u64>,
    pub target_thumbnail: Option<String>,
    pub creator: Option<String>,
    pub has_password: bool,
    pub allow_download: bool,
    pub expires_at: Option<Timestamp>,
    pub expired: bool,
    pub view_count: u64,
    pub last_viewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl ShareLinkResource {
    /// The thumbnails of the assets `links` open, by asset id, looked up together. The links must
    /// be loaded with their asset.
    pub async fn thumbnails(links: &[ShareLink]) -> laravel::Result<HashMap<u64, String>> {
        let assets: Vec<Asset> = links.iter().filter_map(|link| link.asset.as_ref().cloned()).collect();
        let resources = AssetResources::of(&assets).await?;

        Ok(assets
            .into_iter()
            .filter_map(|asset| {
                let id = asset.id;
                resources.make(asset).urls.thumbnail.map(|thumbnail| (id, thumbnail))
            })
            .collect())
    }

    /// The resource for a link loaded with its asset, folder, and creator.
    pub fn new(link: ShareLink, thumbnails: &HashMap<u64, String>) -> Self {
        Self {
            url: link.url(),
            expired: link.is_expired(),
            has_password: link.has_password(),
            target: link
                .asset
                .as_ref()
                .map(|asset| asset.title.clone())
                .or_else(|| link.folder.as_ref().map(|folder| folder.name.clone())),
            target_type: if link.asset_id.is_some() { "asset" } else { "folder" },
            target_thumbnail: link.asset_id.and_then(|id| thumbnails.get(&id).cloned()),
            creator: link.creator.as_ref().map(|user| user.name.clone()),
            id: link.id,
            name: link.name,
            asset_id: link.asset_id,
            folder_id: link.folder_id,
            allow_download: link.allow_download,
            expires_at: link.expires_at,
            view_count: link.view_count,
            last_viewed_at: link.last_viewed_at,
            created_at: link.created_at,
        }
    }
}
