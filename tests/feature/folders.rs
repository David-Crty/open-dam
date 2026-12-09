use app::models::{Asset, Folder, Visibility};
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
async fn deleting_a_folder_trashes_everything_inside(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let parent = Folder::factory().create().await?;
    let child = Folder::factory().inside(&parent).create().await?;
    let asset = Asset::factory().in_folder(&child).create().await?;

    app.delete(format!("/folders/{}", parent.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    app.assert_model_missing(&parent).await;
    app.assert_model_missing(&child).await;
    let asset = Asset::find_or_fail(asset.id).await?;
    assert!(asset.deleted_at.is_some());
    assert_eq!(asset.folder_id, None);

    Ok(())
}
