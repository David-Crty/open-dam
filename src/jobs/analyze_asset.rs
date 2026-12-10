use laravel::model::update;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::actions::derivatives::{self, THUMBNAIL};
use crate::models::{Asset, InstanceSettings};
use crate::support::imaging;
use crate::support::transformations::Transformation;

/// Reads an uploaded image's dimensions, color, and EXIF data, then renders its library thumbnail.
#[derive(Queueable)]
pub struct AnalyzeAsset {
    pub asset_id: u64,
}

#[job]
impl AnalyzeAsset {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut asset) = Asset::find(self.asset_id).await? else {
            return Ok(());
        };

        if !asset.is_transformable() {
            update!(asset {
                analyzed_at: laravel::now()
            })
            .await?;
            return Ok(());
        }

        let limit = InstanceSettings::current().await?.max_upload_bytes();
        let source = asset
            .location()
            .await?
            .disk()?
            .get_with_limit(&asset.path, limit)
            .await?;
        let analysis = tokio::task::spawn_blocking(move || imaging::analyze(&source)).await?;

        let Ok(analysis) = analysis else {
            let error = analysis.err().map(|error| error.to_string());
            update!(asset {
                metadata: json!({ "error": error }),
                analyzed_at: laravel::now()
            })
            .await?;
            return Ok(());
        };

        update!(asset {
            width: analysis.width,
            height: analysis.height,
            dominant_color: &analysis.dominant_color,
            metadata: json!({ "has_alpha": analysis.has_alpha, "exif": analysis.exif }),
            analyzed_at: laravel::now(),
        })
        .await?;

        let thumbnail = Transformation::parse(THUMBNAIL).expect("the thumbnail transformation is valid");
        derivatives::deliver(&asset, &thumbnail, &asset.extension, true).await?;

        Ok(())
    }
}
