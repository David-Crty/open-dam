use app::models::{ApiKey, Asset, Folder, Organization, Permission, User};
use app::support::tokens;
use laravel::db::Json as JsonColumn;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

/// A key with full access to the default organization.
pub async fn key_for(user: &User) -> laravel::Result<String> {
    key_with(user, Organization::DEFAULT_ID, None).await
}

async fn key_with(user: &User, organization_id: u64, scopes: Option<Vec<Permission>>) -> laravel::Result<String> {
    let token = ApiKey::generate_token();
    create!(ApiKey {
        user_id: user.id,
        organization_id,
        name: "CI",
        prefix: &token[..12],
        token_hash: tokens::hash(&token),
        scopes: scopes.map(JsonColumn),
    })
    .await?;

    Ok(token)
}

#[laravel::test]
async fn creating_a_key_shows_it_once(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;

    let response = app
        .post("/settings/api-keys")
        .acting_as(&user)
        .form([("name", "CI"), ("full_access", "1")])
        .await;

    response.assert_redirect_to("/settings/api-keys");
    let page = app
        .get("/settings/api-keys")
        .with_cookies_from(&response)
        .acting_as(&user)
        .await;
    crate::export_page_fixture(&page, "default");
    page.assert_inertia()
        .has_flash("api_key")
        .has_count("keys", 1)
        .missing("keys.0.token_hash")
        .has_count("permissions", Permission::ALL.len())
        .equals("granted", json!(["view-assets"]));

    Ok(())
}

#[laravel::test]
async fn requests_without_a_key_are_rejected(app: Application) {
    app.get("/api/v1/assets")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/api/v1/assets").token("odam_nope").await.assert_unauthorized();
}

#[laravel::test]
async fn keys_list_and_show_assets(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    let token = key_for(&viewer).await?;
    let asset = Asset::factory().tagged(&["logo"]).create().await?;

    app.get("/api/v1/assets?tag=logo")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.public_id", asset.public_id.as_str())
        .assert_json_missing_path("data.0.path");
    app.get(format!("/api/v1/assets/{}", asset.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("id", asset.id);

    Ok(())
}

#[laravel::test]
async fn editor_keys_upload_and_update(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let folder = Folder::factory().create().await?;
    let token = key_for(&editor).await?;

    let response = app
        .post("/api/v1/assets")
        .token(&token)
        .attach("file", Attachment::fake_image("logo.png", 32, 32))
        .form([("folder_id", folder.id.to_string()), ("title", "Logo".to_owned())])
        .await;
    response
        .assert_created()
        .assert_json_path("title", "Logo")
        .assert_json_path("folder_id", folder.id);
    let id = response.json()["id"].as_u64().unwrap();

    app.patch(format!("/api/v1/assets/{id}"))
        .token(&token)
        .json(json!({ "tags": ["Brand"] }))
        .await
        .assert_ok()
        .assert_json_path("tags", json!(["brand"]));

    app.delete(format!("/api/v1/assets/{id}"))
        .token(&token)
        .await
        .assert_no_content();
    assert!(Asset::find_or_fail(id).await?.deleted_at.is_some());

    Ok(())
}

#[laravel::test]
async fn viewer_keys_cannot_change_anything(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    crate::storage().await?;
    let token = key_for(&viewer).await?;

    app.post("/api/v1/assets")
        .token(&token)
        .attach("file", Attachment::fake_image("logo.png", 32, 32))
        .await
        .assert_forbidden();
    app.post("/api/v1/folders")
        .token(&token)
        .json(json!({ "name": "Nope" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn users_revoke_only_their_own_keys(app: Application) -> laravel::Result<()> {
    let owner = crate::viewer().await?;
    let other = crate::viewer().await?;
    key_for(&owner).await?;
    let key = ApiKey::first_where(ApiKey::user_id.eq(owner.id)).await?.unwrap();

    app.delete(format!("/settings/api-keys/{}", key.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.delete(format!("/settings/api-keys/{}", key.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.assert_model_missing(&key).await;

    Ok(())
}

#[laravel::test]
async fn keys_are_scoped_to_what_their_creator_may_do(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.post("/settings/api-keys")
        .acting_as(&editor)
        .json(json!({ "name": "Uploads", "scopes": ["upload-assets", "view-assets"] }))
        .await
        .assert_redirect();
    let key = ApiKey::first_where(ApiKey::name.eq("Uploads")).await?.unwrap();
    assert_eq!(key.organization_id, Organization::DEFAULT_ID);
    assert_eq!(
        key.scopes.map(|scopes| scopes.0),
        Some(vec![Permission::UploadAssets, Permission::ViewAssets])
    );

    app.post("/settings/api-keys")
        .acting_as(&editor)
        .json(json!({ "name": "Too much", "scopes": ["manage-members"] }))
        .await
        .assert_invalid(&["scopes"]);
    app.post("/settings/api-keys")
        .acting_as(&editor)
        .json(json!({ "name": "Nothing" }))
        .await
        .assert_invalid(&["scopes"]);

    Ok(())
}

#[laravel::test]
async fn scoped_keys_only_do_what_their_scopes_allow(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    crate::storage().await?;
    let asset = Asset::factory().create().await?;
    let token = key_with(&editor, Organization::DEFAULT_ID, Some(vec![Permission::UploadAssets])).await?;

    app.post("/api/v1/assets")
        .token(&token)
        .attach("file", Attachment::fake_image("logo.png", 32, 32))
        .await
        .assert_created();
    app.get("/api/v1/assets").token(&token).await.assert_forbidden();
    app.delete(format!("/api/v1/assets/{}", asset.id))
        .token(&token)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn scopes_never_exceed_the_role(app: Application) -> laravel::Result<()> {
    let viewer = crate::viewer().await?;
    crate::storage().await?;
    let token = key_with(&viewer, Organization::DEFAULT_ID, Some(vec![Permission::UploadAssets])).await?;

    app.post("/api/v1/assets")
        .token(&token)
        .attach("file", Attachment::fake_image("logo.png", 32, 32))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn keys_only_reach_their_organization(app: Application) -> laravel::Result<()> {
    let elsewhere = Organization::factory().create().await?;
    let admin = User::factory()
        .admin()
        .member_of(elsewhere.id, "admin")
        .create()
        .await?;
    let token = key_for(&admin).await?;
    let ours = Asset::factory().create().await?;
    let theirs = create!(Asset::factory() { organization_id: elsewhere.id }).await?;

    app.get("/api/v1/assets")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", ours.id);
    app.get(format!("/api/v1/assets/{}", theirs.id))
        .token(&token)
        .await
        .assert_not_found();
    app.patch(format!("/api/v1/assets/{}", theirs.id))
        .token(&token)
        .json(json!({ "title": "Mine now" }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn keys_stop_working_when_their_organization_is_deleted(app: Application) -> laravel::Result<()> {
    let elsewhere = Organization::factory().create().await?;
    let admin = User::factory().member_of(elsewhere.id, "admin").create().await?;
    let token = key_with(&admin, elsewhere.id, None).await?;
    app.get("/api/v1/assets").token(&token).await.assert_ok();

    let mut organization = Organization::find_or_fail(elsewhere.id).await?;
    update!(organization {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/api/v1/assets").token(&token).await.assert_unauthorized();

    Ok(())
}
