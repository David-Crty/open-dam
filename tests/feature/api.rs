use app::models::{ApiKey, Asset, Folder, User};
use app::support::tokens;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn key_for(user: &User) -> laravel::Result<String> {
    let token = ApiKey::generate_token();
    create!(ApiKey {
        user_id: user.id,
        name: "CI",
        prefix: &token[..12],
        token_hash: tokens::hash(&token),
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
        .form([("name", "CI")])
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
        .missing("keys.0.token_hash");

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
