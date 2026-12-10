//! The JSON shapes the pages and the API send for assets, with their delivery URLs, and for presets.

use std::collections::{BTreeSet, HashMap};

use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::derivatives::THUMBNAIL;
use crate::models::{Asset, AssetKind, Folder, OrganizationSettings, Preset, Visibility};
use crate::support::delivery;
use crate::support::transformations::{Step, Transformation};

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
    pub fn new(asset: Asset, visibility: Visibility, settings: &OrganizationSettings) -> Self {
        let transformable = asset.is_transformable();
        let original = delivery::url(&asset.public_id, &asset.extension, "", visibility, settings);
        let variant = |transformation: &str| {
            if transformable {
                Some(delivery::url(
                    &asset.public_id,
                    &asset.extension,
                    transformation,
                    visibility,
                    settings,
                ))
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
        let settings = OrganizationSettings::of(asset.organization_id).await?;

        Ok(Self::new(asset, visibility, &settings))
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
        for id in organization_ids {
            settings.insert(id, OrganizationSettings::of(id).await?);
        }

        Ok(Self { folders, settings })
    }

    /// The resource for one of the assets this was built for.
    pub fn make(&self, asset: Asset) -> AssetResource {
        let settings = &self.settings[&asset.organization_id];
        let visibility = asset
            .folder_id
            .and_then(|id| self.folders.get(&id).copied())
            .unwrap_or(settings.default_visibility);

        AssetResource::new(asset, visibility, settings)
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
