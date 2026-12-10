//! The JSON shapes the pages and the API send for assets, with their delivery URLs, and for presets.

use std::collections::HashMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::derivatives::THUMBNAIL;
use crate::config::dam::Dam;
use crate::models::{Asset, AssetKind, Folder, Preset, Visibility};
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
    pub visibility: Visibility,
    pub transformable: bool,
    pub analyzed: bool,
    pub created_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub urls: AssetUrls,
}

#[derive(Debug, Serialize)]
pub struct AssetUrls {
    pub original: String,
    pub thumbnail: Option<String>,
    pub preview: Option<String>,
}

impl AssetResource {
    pub fn new(asset: Asset, visibility: Visibility) -> Self {
        let transformable = asset.is_transformable();
        let original = delivery::url(&asset.public_id, &asset.extension, "", visibility);
        let variant = |transformation: &str| {
            if transformable {
                Some(delivery::url(
                    &asset.public_id,
                    &asset.extension,
                    transformation,
                    visibility,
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
            visibility,
            transformable,
            analyzed: asset.analyzed_at.is_some(),
            created_at: asset.created_at,
            deleted_at: asset.deleted_at,
        }
    }

    pub async fn one(asset: Asset) -> laravel::Result<Self> {
        let visibility = asset.visibility().await?;
        Ok(Self::new(asset, visibility))
    }

    /// Builds resources for many assets, looking up their folders' visibility in one query.
    pub async fn many(assets: Vec<Asset>) -> laravel::Result<Vec<Self>> {
        let visibilities = Visibilities::of(&assets).await?;

        Ok(assets
            .into_iter()
            .map(|asset| {
                let visibility = visibilities.get(&asset);
                Self::new(asset, visibility)
            })
            .collect())
    }
}

/// The delivery visibility of a set of assets, from their folders or the default.
pub struct Visibilities {
    folders: HashMap<u64, Visibility>,
    default: Visibility,
}

impl Visibilities {
    pub async fn of(assets: &[Asset]) -> laravel::Result<Self> {
        let folder_ids: Vec<u64> = assets.iter().filter_map(|asset| asset.folder_id).collect();
        let folders = Folder::find_many(folder_ids)
            .await?
            .into_iter()
            .map(|folder| (folder.id, folder.visibility))
            .collect();

        Ok(Self {
            folders,
            default: Dam::current().default_visibility(),
        })
    }

    pub fn get(&self, asset: &Asset) -> Visibility {
        asset
            .folder_id
            .and_then(|id| self.folders.get(&id).copied())
            .unwrap_or(self.default)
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
