use laravel::db::Json as JsonColumn;
use laravel::http::{Created, NoContent, UploadedFile};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::actions;
use crate::http::handlers::assets::normalize_tags;
use crate::http::handlers::library::escape_like;
use crate::http::resources::{AssetResource, Visibilities};
use crate::models::{Asset, AssetKind, Folder, LibraryPolicy, StorageLocation, User};

#[laravel::query]
pub struct AssetFilters {
    pub folder_id: Option<u64>,
    pub q: Option<String>,
    pub kind: Option<AssetKind>,
    pub tag: Option<String>,
    #[default = 50]
    #[validate(min_value(1), max_value(200))]
    pub per_page: u32,
}

#[laravel::input]
#[validate(authorize(LibraryPolicy::edit))]
pub struct ApiUpload {
    #[validate(required, file)]
    file: UploadedFile,
    #[validate(exists(Folder::id))]
    folder_id: Option<u64>,
    #[validate(max_length(255))]
    title: Option<String>,
    #[validate(max_length(1000))]
    alt_text: Option<String>,
    #[serde(default)]
    #[validate(max_items(30), each(max_length(50)))]
    tags: Vec<String>,
}

#[laravel::input(fills = Asset)]
#[validate(authorize(LibraryPolicy::edit))]
pub struct ApiAssetChanges {
    #[validate(required, max_length(255))]
    title: Sometimes<String>,
    #[validate(max_length(1000))]
    alt_text: Sometimes<Option<String>>,
    #[validate(max_length(5000))]
    description: Sometimes<Option<String>>,
    #[fill(skip)]
    #[validate(max_items(30), each(max_length(50)))]
    tags: Sometimes<Vec<String>>,
    #[fill(skip)]
    #[validate(exists(Folder::id))]
    folder_id: Sometimes<Option<u64>>,
}

pub async fn index(
    _user: Authenticated<User>,
    Query(filters): Query<AssetFilters>,
) -> laravel::Result<Json<Paginator<AssetResource>>> {
    let mut query = Asset::query().filter(Asset::is_active());
    if let Some(folder_id) = filters.folder_id {
        query = query.filter(Asset::folder_id.eq(folder_id));
    }
    if let Some(search) = &filters.q {
        let pattern = format!("%{}%", escape_like(search));
        query = query.filter(Asset::title.like(&pattern) | Asset::filename.like(&pattern));
    }
    if let Some(kind) = filters.kind {
        query = query.filter(Asset::kind.eq(kind));
    }
    if let Some(tag) = &filters.tag {
        query = query.filter(Asset::tags.json_contains(tag.to_lowercase()));
    }

    let page = query
        .order_by(Asset::created_at.desc())
        .order_by(Asset::id.desc())
        .paginate(u64::from(filters.per_page))
        .await?
        .with_query_string();
    let visibilities = Visibilities::of(page.items()).await?;

    Ok(Json(page.map(|asset| {
        let visibility = visibilities.get(&asset);
        AssetResource::new(asset, visibility)
    })))
}

pub async fn show(_user: Authenticated<User>, asset: Asset) -> laravel::Result<Json<AssetResource>> {
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    Ok(Json(AssetResource::one(asset).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ApiUpload>,
) -> laravel::Result<Created<AssetResource>> {
    let Some(location) = StorageLocation::default_location().await? else {
        laravel::abort!(503, "No storage location is set up for uploads yet.");
    };
    let folder = match form.folder_id {
        Some(id) => Some(Folder::find_or_fail(id).await?),
        None => None,
    };

    let mut asset = actions::assets::upload(&form.file, folder.as_ref(), &user, &location).await?;
    let mut changes = asset.update().tags(JsonColumn(normalize_tags(form.tags)));
    if let Some(title) = &form.title {
        changes = changes.title(title);
    }
    if let Some(alt_text) = &form.alt_text {
        changes = changes.alt_text(alt_text);
    }
    changes.await?;

    Ok(Created(AssetResource::one(asset).await?))
}

pub async fn update(mut asset: Asset, Valid(form): Valid<ApiAssetChanges>) -> laravel::Result<Json<AssetResource>> {
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    let mut changes = asset.update().fill(&form);
    if let Some(tags) = form.tags.present() {
        changes = changes.tags(JsonColumn(normalize_tags(tags.clone())));
    }
    if let Some(folder_id) = form.folder_id.present() {
        changes = changes.folder_id(*folder_id);
    }
    changes.await?;

    Ok(Json(AssetResource::one(asset).await?))
}

/// Moves the asset to the trash, where it stays restorable until the trash is purged.
pub async fn destroy(user: Authenticated<User>, mut asset: Asset) -> laravel::Result<NoContent> {
    user.authorize(LibraryPolicy::edit, ()).await?;
    laravel::abort_if(asset.deleted_at.is_some(), 404)?;

    actions::assets::trash(&mut asset).await?;

    Ok(NoContent)
}
