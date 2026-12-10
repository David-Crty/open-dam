use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::resources::{AssetResource, Visibilities};
use crate::models::{Asset, Folder, ShareLink};

#[laravel::query]
pub struct SharedFolderQuery {
    pub folder: Option<u64>,
}

/// The public page behind a share link: one asset, or a folder visitors can browse into.
pub async fn show(
    Params(token): Params<String>,
    Query(query): Query<SharedFolderQuery>,
    session: Session,
) -> laravel::Result<Page> {
    let mut link = find_active(&token).await?;
    let share = json!({ "token": link.token, "name": link.name, "allow_download": link.allow_download });

    if !is_unlocked(&link, &session) {
        return Ok(inertia::render("Shared/Unlock", props! { share }));
    }

    update!(link { view_count += 1, last_viewed_at: laravel::now() })
        .quietly()
        .await?;

    if let Some(asset_id) = link.asset_id {
        let asset = Asset::query()
            .filter(Asset::id.eq(asset_id) & Asset::is_active())
            .first()
            .await?
            .or_abort(404)?;
        return Ok(inertia::render(
            "Shared/Show",
            props! { share, asset => AssetResource::one(asset).await? },
        ));
    }

    let root = Folder::find_or_fail(link.folder_id.or_abort(404)?).await?;
    let current = match query.folder {
        Some(id) => Folder::find(id).await?.or_abort(404)?,
        None => root.clone(),
    };
    laravel::abort_unless(root.contains(&current).await?, 404)?;

    let breadcrumbs: Vec<Folder> = current
        .ancestry()
        .await?
        .into_iter()
        .skip_while(|folder| folder.id != root.id)
        .collect();
    let folders = Folder::children_of(current.organization_id, Some(current.id)).await?;
    let page = Asset::query()
        .filter(Asset::folder_id.eq(current.id) & Asset::is_active())
        .order_by(Asset::title)
        .order_by(Asset::id)
        .paginate(60)
        .await?
        .with_query_string();
    let visibilities = Visibilities::of(page.items()).await?;
    let assets = page.map(|asset| {
        let visibility = visibilities.get(&asset);
        AssetResource::new(asset, visibility)
    });

    Ok(inertia::render(
        "Shared/Folder",
        props! { share, folder => current, breadcrumbs, folders, assets },
    ))
}

/// Finds the share link a token names, unless it has expired.
pub async fn find_active(token: &str) -> laravel::Result<ShareLink> {
    let link = ShareLink::first_where(ShareLink::token.eq(token))
        .await?
        .or_abort(404)?;
    laravel::abort_if(link.is_expired(), 404)?;

    Ok(link)
}

pub fn unlock_key(link: &ShareLink) -> String {
    format!("unlocked_shares.{}", link.id)
}

pub fn is_unlocked(link: &ShareLink, session: &Session) -> bool {
    !link.has_password() || session.get::<bool>(&unlock_key(link)).unwrap_or(false)
}

/// Whether an asset is what the link shares, or sits inside the folder it shares.
pub async fn covers(link: &ShareLink, asset: &Asset) -> laravel::Result<bool> {
    if asset.deleted_at.is_some() {
        return Ok(false);
    }
    if let Some(asset_id) = link.asset_id {
        return Ok(asset_id == asset.id);
    }

    let (Some(root_id), Some(folder_id)) = (link.folder_id, asset.folder_id) else {
        return Ok(false);
    };
    let root = Folder::find_or_fail(root_id).await?;
    let folder = Folder::find_or_fail(folder_id).await?;

    root.contains(&folder).await
}
