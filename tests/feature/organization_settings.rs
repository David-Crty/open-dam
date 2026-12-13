use app::models::{Organization, User, Visibility};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn settings() -> Value {
    json!({
        "default_visibility": "private",
        "signed_transformations": true,
        "max_upload_mb": 50,
        "trash_retention_days": 7,
        "dynamic_images": false,
        "dynamic_images_path": "renders/dynamic",
        "dynamic_images_ttl_days": 14,
    })
}

async fn signing_secret() -> laravel::Result<String> {
    Ok(Organization::find_or_fail(Organization::DEFAULT_ID)
        .await?
        .signing_secret
        .to_string())
}

#[laravel::test]
async fn admins_see_their_organizations_settings(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let organization = Organization::find_or_fail(Organization::DEFAULT_ID).await?;

    let response = app.get("/settings/general").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/General")
        .equals("settings.default_visibility", "public")
        .equals("settings.trash_retention_days", 30)
        .equals("limits.max_upload_mb", 100)
        .equals("limits.dynamic_images", false)
        .equals("signing_secret", organization.signing_secret.as_str());
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn admins_regenerate_the_signing_secret(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let editor = crate::editor().await?;
    let before = signing_secret().await?;

    app.post("/settings/signing-secret")
        .acting_as(&editor)
        .await
        .assert_forbidden();
    assert_eq!(signing_secret().await?, before);

    app.post("/settings/signing-secret")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/general");
    assert_ne!(signing_secret().await?, before);

    Ok(())
}

#[laravel::test]
async fn admins_change_their_organizations_settings(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.put("/settings/general")
        .acting_as(&admin)
        .json(settings())
        .await
        .assert_redirect_to("/settings/general");

    let saved = Organization::find_or_fail(Organization::DEFAULT_ID).await?.settings;
    assert_eq!(saved.default_visibility, Visibility::Private);
    assert!(saved.signed_transformations);
    assert_eq!(saved.max_upload_mb, 50);
    assert_eq!(saved.trash_retention_days, 7);
    assert_eq!(saved.dynamic_images_path, "renders/dynamic");
    assert_eq!(saved.dynamic_images_ttl_days, 14);

    Ok(())
}

#[laravel::test]
async fn settings_stay_within_what_the_instance_allows(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    crate::configure_instance(|instance| instance.max_upload_mb = 20).await?;

    let mut body = settings();
    body["dynamic_images"] = json!(true);
    app.put("/settings/general")
        .acting_as(&admin)
        .json(body)
        .await
        .assert_invalid(&["max_upload_mb", "dynamic_images"]);

    let mut body = settings();
    body["dynamic_images_path"] = json!("../elsewhere");
    app.put("/settings/general")
        .acting_as(&admin)
        .json(body)
        .await
        .assert_invalid(&["dynamic_images_path"]);

    Ok(())
}

#[laravel::test]
async fn a_lower_instance_limit_narrows_saved_settings(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    crate::configure_organization(Organization::DEFAULT_ID, |settings| settings.max_upload_mb = 80).await?;
    crate::configure_instance(|instance| instance.max_upload_mb = 10).await?;

    app.get("/library")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("max_upload_mb", 10);

    Ok(())
}

#[laravel::test]
async fn only_members_who_manage_settings_change_them(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.get("/settings/general").acting_as(&editor).await.assert_forbidden();
    app.put("/settings/general")
        .acting_as(&editor)
        .json(settings())
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn each_organization_has_its_own_settings(app: Application) -> laravel::Result<()> {
    let acme = Organization::factory().create().await?;
    let admin = User::factory().member_of(acme.id, "admin").create().await?;

    let response = app
        .put("/current-organization")
        .acting_as(&admin)
        .form([("organization_id", acme.id.to_string())])
        .await;
    app.put("/settings/general")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .json(settings())
        .await
        .assert_redirect_to("/settings/general");

    let acme = Organization::find_or_fail(acme.id).await?;
    let default = Organization::find_or_fail(Organization::DEFAULT_ID).await?;
    assert_eq!(acme.settings.trash_retention_days, 7);
    assert_eq!(default.settings.trash_retention_days, 30);

    Ok(())
}
