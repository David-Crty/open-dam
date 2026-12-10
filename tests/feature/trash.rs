use app::models::{Asset, Derivative, Folder, Organization};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_trash_lists_trashed_assets(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let orphan = create!(Asset::factory().trashed() {
        title: "Spring flyer",
        deleted_folder_path: Some("Marketing / Campaigns"),
    })
    .await?;
    let trashed = create!(Asset::factory().trashed() { title: "Old banner", filename: "old-banner.jpg" }).await?;
    Asset::factory().create().await?;

    let response = app.get("/trash").acting_as(&editor).await;
    crate::export_page_fixture(&response, "default");
    response
        .assert_inertia()
        .component("Trash/Index")
        .has_count("assets.data", 2)
        .equals("assets.data.0.id", trashed.id)
        .equals("assets.data.1.id", orphan.id)
        .equals("assets.data.1.deleted_folder_path", "Marketing / Campaigns");

    Ok(())
}

#[laravel::test]
async fn restoring_returns_assets_to_their_folder(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let folder = Folder::factory().create().await?;
    let asset = Asset::factory().in_folder(&folder).trashed().create().await?;

    app.post(format!("/trash/{}/restore", asset.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    let asset = Asset::find_or_fail(asset.id).await?;
    assert!(asset.deleted_at.is_none());
    assert_eq!(asset.folder_id, Some(folder.id));

    Ok(())
}

#[laravel::test]
async fn restoring_an_asset_whose_folder_was_deleted_puts_it_at_the_root(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let marketing = create!(Folder::factory() { name: "Marketing" }).await?;
    let campaigns = create!(Folder::factory().inside(&marketing) { name: "Campaigns" }).await?;
    let banners = create!(Folder::factory().inside(&campaigns) { name: "Banners" }).await?;
    let asset = Asset::factory().in_folder(&banners).create().await?;
    let elsewhere = Asset::factory().in_folder(&marketing).trashed().create().await?;

    app.delete(format!("/folders/{}", campaigns.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let trashed = Asset::find_or_fail(asset.id).await?;
    assert!(trashed.deleted_at.is_some());
    assert_eq!(trashed.folder_id, None);
    assert_eq!(
        trashed.deleted_folder_path.as_deref(),
        Some("Marketing / Campaigns / Banners")
    );

    let response = app.post(format!("/trash/{}/restore", asset.id)).acting_as(&admin).await;
    response.assert_redirect_to("/trash");
    app.get("/trash")
        .with_cookies_from(&response)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .flash(
            "toast",
            "Restored to the library root, because its folder “Marketing / Campaigns / Banners” was deleted.",
        );
    let restored = Asset::find_or_fail(asset.id).await?;
    assert!(restored.deleted_at.is_none());
    assert_eq!((restored.folder_id, restored.deleted_folder_path), (None, None));

    let response = app
        .post(format!("/trash/{}/restore", elsewhere.id))
        .acting_as(&admin)
        .await;
    app.get("/trash")
        .with_cookies_from(&response)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .flash("toast", "Restored.");
    assert_eq!(Asset::find_or_fail(elsewhere.id).await?.folder_id, Some(marketing.id));

    Ok(())
}

#[laravel::test]
async fn purging_deletes_the_files_for_good(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let location = crate::storage().await?;
    let asset = crate::upload(&app, &editor, None).await?;
    app.delete(format!("/assets/{}", asset.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    app.delete(format!("/trash/{}", asset.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    app.assert_model_missing(&asset).await;
    assert!(!location.disk()?.exists(&asset.path).await?);
    assert!(
        !Derivative::query()
            .filter(Derivative::asset_id.eq(asset.id))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn purging_keeps_files_another_asset_still_uses(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let location = crate::storage().await?;
    let first = crate::upload(&app, &editor, None).await?;
    let second = crate::upload(&app, &editor, None).await?;
    app.delete(format!("/assets/{}", first.id)).acting_as(&editor).await;

    app.delete(format!("/trash/{}", first.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    assert!(location.disk()?.exists(&second.path).await?);

    Ok(())
}

#[laravel::test]
async fn active_assets_cannot_be_purged(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let asset = Asset::factory().create().await?;

    app.delete(format!("/trash/{}", asset.id))
        .acting_as(&editor)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_scheduled_purge_removes_only_expired_trash(app: Application) -> laravel::Result<()> {
    let old = Asset::factory().trashed().create().await?;
    app.travel(31.days());
    let recent = Asset::factory().trashed().create().await?;

    let purged = app::actions::assets::purge_expired_trash().await?;

    assert_eq!(purged, 1);
    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;

    Ok(())
}

#[laravel::test]
async fn each_organization_keeps_its_trash_for_its_own_retention(app: Application) -> laravel::Result<()> {
    let acme = Organization::factory().create().await?;
    crate::configure_organization(acme.id, |settings| settings.trash_retention_days = 7).await?;
    let ours = Asset::factory().trashed().create().await?;
    let theirs = create!(Asset::factory().trashed() { organization_id: acme.id }).await?;
    app.travel(8.days());

    let purged = app::actions::assets::purge_expired_trash().await?;

    assert_eq!(purged, 1);
    app.assert_model_missing(&theirs).await;
    app.assert_model_exists(&ours).await;

    Ok(())
}
