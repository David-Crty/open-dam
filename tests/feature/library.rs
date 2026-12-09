use app::models::{Asset, AssetKind, Folder, Visibility};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_must_log_in(app: Application) -> laravel::Result<()> {
    crate::admin().await?;

    app.get("/library").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_library_lists_the_root_and_its_folders(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;
    let folder = Folder::factory().create().await?;
    let root = Asset::factory().create().await?;
    Asset::factory().in_folder(&folder).create().await?;
    Asset::factory().trashed().create().await?;

    let response = app.get("/library").acting_as(&user).await;
    crate::export_page_fixture(&response, "viewer");
    response
        .assert_ok()
        .assert_inertia()
        .component("Library/Index")
        .has_count("assets.data", 1)
        .equals("assets.data.0.id", root.id)
        .has_count("folders", 1)
        .has("assets.data.0.urls.thumbnail");

    Ok(())
}

#[laravel::test]
async fn opening_a_folder_lists_its_assets_and_breadcrumbs(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;
    let parent = Folder::factory().create().await?;
    let child = Folder::factory().inside(&parent).create().await?;
    let inside = Asset::factory().in_folder(&child).create().await?;

    let response = app.get(format!("/library?folder={}", child.id)).acting_as(&user).await;
    crate::export_page_fixture(&response, "folder");
    response
        .assert_inertia()
        .has_count("assets.data", 1)
        .equals("assets.data.0.id", inside.id)
        .has_count("breadcrumbs", 2);

    Ok(())
}

#[laravel::test]
async fn searching_looks_through_titles_and_tags(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;
    let folder = Folder::factory().create().await?;
    let match_by_title = create!(Asset::factory() { title: "Beach sunset" }).await?;
    let match_by_tag = Asset::factory().in_folder(&folder).tagged(&["summer"]).create().await?;
    create!(Asset::factory() { title: "Office" }).await?;

    app.get("/library?q=sunset")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("assets.data", 1)
        .equals("assets.data.0.id", match_by_title.id);

    app.get("/library?tag=Summer")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("assets.data", 1)
        .equals("assets.data.0.id", match_by_tag.id);

    Ok(())
}

#[laravel::test]
async fn editors_see_folders_assets_and_the_upload_limit(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    create!(Folder::factory() { name: "Campaigns" }).await?;
    create!(Folder::factory() { name: "Internal", visibility: Visibility::Private }).await?;
    create!(Asset::factory().tagged(&["summer", "beach"]) { title: "Beach sunset" }).await?;
    create!(Asset::factory() {
        title: "Brand guidelines",
        filename: "brand-guidelines.pdf",
        kind: AssetKind::Document,
        mime_type: "application/pdf",
        extension: "pdf",
        width: None::<u32>,
        height: None::<u32>,
    })
    .await?;

    let response = app.get("/library").acting_as(&editor).await;

    response
        .assert_inertia()
        .component("Library/Index")
        .has_count("folders", 2)
        .has_count("assets.data", 2)
        .equals("max_upload_mb", 100);
    crate::export_page_fixture(&response, "default");

    Ok(())
}
