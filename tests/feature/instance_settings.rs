use app::models::InstanceSettings;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn super_admins_see_the_instance_settings(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    let response = app.get("/settings/instance").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Instance")
        .equals("settings.max_dimension", 5000)
        .equals("settings.dynamic_images", false)
        .equals("settings.dynamic_local_root", "storage/app/sources");
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn super_admins_change_the_instance_settings(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    app.put("/settings/instance")
        .acting_as(&admin)
        .json(json!({
            "max_dimension": 8000,
            "max_upload_mb": 500,
            "dynamic_images": true,
            "dynamic_local_root": "/srv/sources",
            "dynamic_allow_private_urls": true,
        }))
        .await
        .assert_redirect_to("/settings/instance");

    assert_eq!(
        InstanceSettings::current().await?,
        InstanceSettings {
            max_dimension: 8000,
            max_upload_mb: 500,
            dynamic_images: true,
            dynamic_local_root: "/srv/sources".to_owned(),
            dynamic_allow_private_urls: true,
        }
    );

    Ok(())
}

#[laravel::test]
async fn instance_settings_are_validated(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    app.put("/settings/instance")
        .acting_as(&admin)
        .json(json!({
            "max_dimension": 0,
            "max_upload_mb": 100,
            "dynamic_images": false,
            "dynamic_local_root": "",
            "dynamic_allow_private_urls": false,
        }))
        .await
        .assert_invalid(&["max_dimension", "dynamic_local_root"]);

    Ok(())
}

#[laravel::test]
async fn organization_admins_cannot_change_the_instance(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.get("/settings/instance").acting_as(&admin).await.assert_forbidden();
    app.put("/settings/instance")
        .acting_as(&admin)
        .json(json!({ "max_dimension": 9000 }))
        .await
        .assert_forbidden();

    Ok(())
}
