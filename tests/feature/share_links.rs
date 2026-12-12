use app::models::{Asset, Folder, ShareLink};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

#[laravel::test]
async fn editors_share_an_asset(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;

    app.post("/share-links")
        .acting_as(&editor)
        .from(&format!("/assets/{}", asset.id))
        .form([
            ("name", "For the agency"),
            ("asset_id", &asset.id.to_string()),
            ("password", "letmein"),
            ("allow_download", "1"),
        ])
        .await
        .assert_redirect();

    let link = ShareLink::first_where(ShareLink::asset_id.eq(asset.id))
        .await?
        .expect("the link exists");
    assert!(link.has_password());
    assert!(link.allow_download);
    assert_eq!(link.created_by, Some(editor.id));

    Ok(())
}

#[laravel::test]
async fn a_link_shares_one_asset_or_one_folder(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.post("/share-links")
        .acting_as(&editor)
        .from("/share-links")
        .form([("name", "Nothing")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn anyone_with_the_link_sees_the_asset(app: Application) -> laravel::Result<()> {
    let asset = create!(Asset::factory() { title: "Beach sunset", description: "Taken in Biarritz." }).await?;
    let link =
        create!(ShareLink::factory() { name: "For the agency", asset_id: asset.id, allow_download: true }).await?;

    let response = app.get(format!("/s/{}", link.token)).await;
    crate::export_page_fixture(&response, "default");
    response
        .assert_inertia()
        .component("Shared/Show")
        .equals("asset.id", asset.id);

    assert_eq!(ShareLink::find_or_fail(link.id).await?.view_count, 1);

    Ok(())
}

#[laravel::test]
async fn folder_links_browse_inside_but_not_outside(app: Application) -> laravel::Result<()> {
    let root = create!(Folder::factory() { name: "Press kit" }).await?;
    let child = create!(Folder::factory().inside(&root) { name: "Logos" }).await?;
    let elsewhere = Folder::factory().create().await?;
    create!(Asset::factory().in_folder(&child) { title: "Logo dark" }).await?;
    let link = create!(ShareLink::factory() { name: "Press kit", folder_id: root.id, allow_download: true }).await?;

    app.get(format!("/s/{}", link.token))
        .await
        .assert_inertia()
        .component("Shared/Folder")
        .has_count("folders", 1);
    let response = app.get(format!("/s/{}?folder={}", link.token, child.id)).await;
    crate::export_page_fixture(&response, "default");
    response.assert_inertia().has_count("assets.data", 1);
    app.get(format!("/s/{}?folder={}", link.token, elsewhere.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn password_protected_links_unlock_with_the_password(app: Application) -> laravel::Result<()> {
    let asset = Asset::factory().create().await?;
    let link = create!(ShareLink::factory() { asset_id: asset.id, password: "letmein" }).await?;
    let page = format!("/s/{}", link.token);

    let locked = app.get(&page).await;
    locked.assert_inertia().component("Shared/Unlock").missing("asset");
    crate::export_page_fixture(&locked, "default");

    app.post(format!("{page}/unlock"))
        .from(&page)
        .form([("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    let unlocked = app.post(format!("{page}/unlock")).form([("password", "letmein")]).await;
    unlocked.assert_redirect_to(&page);
    app.get(&page)
        .with_cookies_from(&unlocked)
        .await
        .assert_inertia()
        .component("Shared/Show");

    Ok(())
}

#[laravel::test]
async fn expired_links_stop_working(app: Application) -> laravel::Result<()> {
    let asset = Asset::factory().create().await?;
    let link = create!(ShareLink::factory() { asset_id: asset.id, expires_at: laravel::now() }).await?;

    app.travel(1.minutes());

    app.get(format!("/s/{}", link.token)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn downloads_follow_the_link_settings(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    let other = Asset::factory().create().await?;
    let allowed = create!(ShareLink::factory() { asset_id: asset.id, allow_download: true }).await?;
    let denied = create!(ShareLink::factory() { asset_id: asset.id, allow_download: false }).await?;

    app.get(format!("/s/{}/assets/{}/download", allowed.token, asset.id))
        .await
        .assert_ok()
        .assert_download("Summer Campaign.png");
    app.get(format!("/s/{}/assets/{}/download", denied.token, asset.id))
        .await
        .assert_not_found();
    app.get(format!("/s/{}/assets/{}/download", allowed.token, other.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn editors_revoke_links(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;
    let link = create!(ShareLink::factory() { asset_id: asset.id }).await?;

    app.delete(format!("/share-links/{}", link.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    app.assert_model_missing(&link).await;
    app.get(format!("/s/{}", link.token)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_share_links_page_lists_every_link(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = create!(Asset::factory() { title: "Beach sunset" }).await?;
    let folder = create!(Folder::factory() { name: "Campaigns" }).await?;
    create!(ShareLink::factory() { name: "For the agency", asset_id: asset.id, created_by: editor.id, password: "secret" })
        .await?;
    create!(ShareLink::factory() { name: "Press kit", folder_id: folder.id, expires_at: laravel::now().minus(1.days()) })
        .await?;

    let response = app.get("/share-links").acting_as(&editor).await;

    response
        .assert_inertia()
        .component("ShareLinks/Index")
        .has_count("links.data", 2)
        .equals("counts", json!({ "all": 2, "active": 1, "expired": 1 }));
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn the_share_links_page_lists_active_or_expired_links(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;
    create!(ShareLink::factory() { name: "Open", asset_id: asset.id }).await?;
    create!(ShareLink::factory() { name: "Open for a week", asset_id: asset.id, expires_at: laravel::now().plus(7.days()) })
        .await?;
    create!(ShareLink::factory() { name: "Closed", asset_id: asset.id, expires_at: laravel::now().minus(1.days()) })
        .await?;

    app.get("/share-links?status=active")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("links.data", 2)
        .equals("filters.status", "active");
    app.get("/share-links?status=expired")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("links.data", 1)
        .equals("links.data.0.name", "Closed");

    Ok(())
}

#[laravel::test]
async fn the_share_links_page_is_paginated(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset_id = Asset::factory().create().await?.id;
    ShareLink::factory()
        .count(55)
        .state(move |link, _| link.asset_id(asset_id))
        .sequence(|link, _, index| link.name(format!("link-{index:02}")))
        .insert()
        .await?;

    app.get("/share-links?page=2")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("links.data", 5)
        .equals("links.data.0.name", "link-04")
        .equals("links.total", 55)
        .equals("counts.all", 55);

    Ok(())
}
