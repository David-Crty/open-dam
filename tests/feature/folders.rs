use app::models::{Asset, Folder, Visibility};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_create_folders_that_inherit_visibility(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let parent = Folder::factory().private().create().await?;

    app.post("/folders")
        .acting_as(&editor)
        .form([("name", "Campaigns"), ("parent_id", &parent.id.to_string())])
        .await
        .assert_redirect();

    let folder = Folder::first_where(Folder::name.eq("Campaigns"))
        .await?
        .expect("the folder exists");
    assert_eq!(folder.parent_id, Some(parent.id));
    assert_eq!(folder.visibility, Visibility::Private);

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_create_folders(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;

    app.post("/folders")
        .acting_as(&viewer)
        .form([("name", "Nope")])
        .await
        .assert_forbidden();
    app.assert_database_missing("folders", json!({ "name": "Nope" })).await;

    Ok(())
}

#[laravel::test]
async fn sibling_folders_need_distinct_names(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    Folder::factory()
        .state(|folder, _| folder.name("Brand"))
        .create()
        .await?;

    app.post("/folders")
        .acting_as(&editor)
        .from("/library")
        .form([("name", "Brand")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn a_folder_cannot_move_inside_itself(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let parent = Folder::factory().create().await?;
    let child = Folder::factory().inside(&parent).create().await?;

    app.patch(format!("/folders/{}", parent.id))
        .acting_as(&editor)
        .from("/library")
        .json(json!({ "parent_id": child.id }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn deleting_a_folder_trashes_everything_inside_and_remembers_where_it_was(
    app: Application,
) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let marketing = create!(Folder::factory() { name: "Marketing" }).await?;
    let campaigns = create!(Folder::factory().inside(&marketing) { name: "Campaigns" }).await?;
    let banners = create!(Folder::factory().inside(&campaigns) { name: "Banners" }).await?;
    let asset = Asset::factory().in_folder(&banners).create().await?;
    let already_trashed = Asset::factory().in_folder(&campaigns).trashed().create().await?;
    let outside = Asset::factory().in_folder(&marketing).create().await?;
    app.travel(1.hours());

    app.delete(format!("/folders/{}", campaigns.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    app.assert_model_missing(&campaigns).await;
    app.assert_model_missing(&banners).await;
    let asset = Asset::find_or_fail(asset.id).await?;
    assert!(asset.deleted_at.is_some());
    assert_eq!(asset.folder_id, None);
    assert_eq!(
        asset.deleted_folder_path.as_deref(),
        Some("Marketing / Campaigns / Banners")
    );
    let trashed = Asset::find_or_fail(already_trashed.id).await?;
    assert_eq!(trashed.deleted_at, already_trashed.deleted_at);
    assert_eq!(trashed.deleted_folder_path.as_deref(), Some("Marketing / Campaigns"));
    let outside = Asset::find_or_fail(outside.id).await?;
    assert_eq!((outside.deleted_at, outside.deleted_folder_path), (None, None));

    Ok(())
}
