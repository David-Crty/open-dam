use laravel::prelude::*;
use laravel::storage::FileResponse;

use crate::http::handlers::shared;
use crate::models::Asset;

/// Downloads an original file through a share link that allows downloads.
pub async fn show(Params((token, asset_id)): Params<(String, u64)>, session: Session) -> laravel::Result<FileResponse> {
    let link = shared::find_active(&token).await?;
    laravel::abort_unless(link.allow_download && shared::is_unlocked(&link, &session), 404)?;

    let asset = Asset::find_or_fail(asset_id).await?;
    laravel::abort_unless(shared::covers(&link, &asset).await?, 404)?;

    let disk = asset.location().await?.disk()?;
    Ok(disk
        .download(&asset.path)?
        .name(&asset.filename)
        .content_type(&asset.mime_type))
}
