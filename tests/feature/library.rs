use app::models::{Asset, AssetKind, Folder, Organization, Preset, ShareLink, User, Visibility};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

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
async fn filtering_by_uploader_and_modification_date(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory().editor() { name: "Ada" }).await?;
    let bob = create!(User::factory().viewer() { name: "Bob" }).await?;
    let uploaded = |at: &str, by: &User| {
        app.travel_to(at.parse::<Timestamp>().unwrap());
        create!(Asset::factory() { uploaded_by: Some(by.id) })
    };
    let last_year = uploaded("2025-12-31T23:00:00Z", &ada).await?;
    let spring = uploaded("2026-04-01T10:00:00Z", &bob).await?;
    let this_week = uploaded("2026-06-12T10:00:00Z", &ada).await?;
    let today = uploaded("2026-06-15T08:00:00Z", &bob).await?;
    app.travel_to("2026-06-15T12:00:00Z".parse::<Timestamp>()?);

    assert_eq!(asset_ids(&app, &ada, "modified=today").await, [today.id]);
    assert_eq!(
        asset_ids(&app, &ada, "modified=past_week").await,
        [today.id, this_week.id]
    );
    assert_eq!(
        asset_ids(&app, &ada, "modified=past_month").await,
        [today.id, this_week.id]
    );
    assert_eq!(
        asset_ids(&app, &ada, "modified=this_year").await,
        [today.id, this_week.id, spring.id]
    );
    assert_eq!(asset_ids(&app, &ada, "modified=last_year").await, [last_year.id]);
    assert_eq!(
        asset_ids(&app, &ada, &format!("uploader={}", ada.id)).await,
        [this_week.id, last_year.id]
    );

    app.get("/library")
        .acting_as(&ada)
        .await
        .assert_inertia()
        .has_count("people", 2)
        .equals("people.0.name", "Ada")
        .equals("people.1.name", "Bob")
        .equals("assets.data.0.uploaded_by", bob.id);

    Ok(())
}

#[laravel::test]
async fn the_folder_tree_counts_the_assets_directly_inside_each_folder(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;
    let parent = create!(Folder::factory() { name: "A parent" }).await?;
    let child = create!(Folder::factory().inside(&parent) { name: "B child" }).await?;
    Asset::factory().in_folder(&parent).count(2).create().await?;
    Asset::factory().in_folder(&parent).trashed().create().await?;
    Asset::factory().in_folder(&child).create().await?;
    Asset::factory().create().await?;

    app.get("/library")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tree.0.id", parent.id)
        .equals("tree.0.assets_count", 2)
        .equals("tree.1.id", child.id)
        .equals("tree.1.assets_count", 1);

    Ok(())
}

#[laravel::test]
async fn editors_see_folders_assets_and_the_upload_limit(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    create!(Folder::factory() { name: "Campaigns" }).await?;
    create!(Folder::factory() { name: "Internal", visibility: Visibility::Private }).await?;
    create!(Asset::factory().tagged(&["summer", "beach"]) { title: "Beach sunset", uploaded_by: Some(editor.id) })
        .await?;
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
        .has_count("people", 1)
        .equals("max_upload_mb", 100);
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn each_organization_sees_only_its_own_library(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let elsewhere = Organization::factory().create().await?;
    let ours = Asset::factory().create().await?;
    let theirs = create!(Asset::factory() { organization_id: elsewhere.id }).await?;
    let their_folder = create!(Folder::factory() { organization_id: elsewhere.id }).await?;
    create!(Preset::factory() { organization_id: elsewhere.id }).await?;
    create!(ShareLink::factory() { organization_id: elsewhere.id, asset_id: theirs.id }).await?;

    app.get("/library")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("assets.data", 1)
        .equals("assets.data.0.id", ours.id)
        .has_count("folders", 0)
        .has_count("tree", 0);
    app.get("/library?q=a")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("assets.data", 1);
    app.get("/presets?q=c_fill")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("presets.data", 0);
    app.get("/share-links?status=active")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("links.data", 0)
        .equals("counts.all", 0);
    app.get(format!("/library?folder={}", their_folder.id))
        .acting_as(&editor)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn another_organizations_records_are_out_of_reach(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let elsewhere = Organization::factory().create().await?;
    let theirs = create!(Asset::factory() { organization_id: elsewhere.id }).await?;
    let their_folder = create!(Folder::factory() { organization_id: elsewhere.id }).await?;

    app.get(format!("/assets/{}", theirs.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.patch(format!("/assets/{}", theirs.id))
        .acting_as(&editor)
        .form([("title", "Mine now")])
        .await
        .assert_not_found();
    app.delete(format!("/assets/{}", theirs.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.delete(format!("/folders/{}", their_folder.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.post("/folder-paths")
        .acting_as(&editor)
        .json(json!({ "parent_id": their_folder.id, "paths": ["Leak"] }))
        .await
        .assert_not_found();
    app.delete("/asset-batch")
        .acting_as(&editor)
        .json(json!({ "ids": [theirs.id] }))
        .await
        .assert_redirect();
    app.post("/assets")
        .acting_as(&editor)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("logo.png", 8, 8))
        .form([("folder_id", their_folder.id.to_string())])
        .await
        .assert_not_found();
    app.post("/share-links")
        .acting_as(&editor)
        .form([("name", "Leak"), ("asset_id", &theirs.id.to_string())])
        .await
        .assert_not_found();

    app.assert_model_exists(&their_folder).await;
    assert!(Asset::find_or_fail(theirs.id).await?.deleted_at.is_none());

    Ok(())
}

async fn asset_ids(app: &Application, user: &User, query: &str) -> Vec<u64> {
    let page = app
        .get(format!("/library?{query}"))
        .acting_as(user)
        .await
        .assert_inertia();
    page.prop("assets.data")
        .and_then(|assets| assets.as_array())
        .into_iter()
        .flatten()
        .filter_map(|asset| asset["id"].as_u64())
        .collect()
}
