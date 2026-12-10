use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Asset, OrganizationSettings, Permission, User};
use crate::rules::ValidTransformation;
use crate::support::delivery;
use crate::support::transformations::Transformation;

#[laravel::input]
#[validate(authenticated)]
pub struct UrlRequest {
    #[serde(default)]
    #[validate(max_length(1000), ValidTransformation::new())]
    transformation: String,
    #[validate(max_length(10))]
    extension: Option<String>,
}

/// Builds a delivery URL for a transformation, signed when the asset or settings need it.
pub async fn store(
    user: Authenticated<User>,
    asset: Asset,
    Valid(form): Valid<UrlRequest>,
) -> laravel::Result<Json<Value>> {
    user.authorize(Permission::ViewAssets, &asset).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    let transformation = Transformation::parse(&form.transformation)?;
    let extension = form
        .extension
        .map(|extension| extension.to_ascii_lowercase())
        .filter(|extension| extension.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| asset.extension.clone());
    let url = delivery::url(
        &asset.public_id,
        &extension,
        &transformation.to_string(),
        asset.visibility().await?,
        &OrganizationSettings::of(asset.organization_id).await?,
    );

    Ok(Json(json!({
        "url": url,
        "transformation": transformation,
    })))
}
