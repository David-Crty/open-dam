use app::models::{Asset, Driver, Organization, S3Credentials, StorageLocation, StorageSettings};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn super_admins_add_local_storage_after_a_write_check(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    let current = crate::storage().await?;
    let root = std::env::temp_dir()
        .join("open-dam-tests")
        .join(laravel::str::random(12));

    app.post("/settings/storage-locations")
        .acting_as(&admin)
        .form([
            ("name", "Archive"),
            ("driver", "local"),
            ("root", root.to_str().unwrap()),
            ("is_default", "1"),
        ])
        .await
        .assert_redirect_to("/settings/storage-locations");

    let archive = StorageLocation::first_where(StorageLocation::name.eq("Archive"))
        .await?
        .unwrap();
    assert_eq!(archive.driver, Driver::Local);
    assert!(archive.is_default);
    assert!(!StorageLocation::find_or_fail(current.id).await?.is_default);

    Ok(())
}

#[laravel::test]
async fn unreachable_s3_storage_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.post("/settings/storage-locations")
        .acting_as(&admin)
        .from("/settings/storage-locations")
        .form([
            ("name", "Broken bucket"),
            ("driver", "s3"),
            ("bucket", "missing"),
            ("region", "us-east-1"),
            ("endpoint", "http://127.0.0.1:9"),
            ("path_style", "1"),
            ("access_key_id", "key"),
            ("secret_access_key", "secret"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.assert_database_missing("storage_locations", json!({ "name": "Broken bucket" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn locations_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let spare = StorageLocation::factory()
        .state(|location, _| location.is_default(false))
        .create()
        .await?;
    Asset::factory().on(&spare).create().await?;

    app.delete(format!("/settings/storage-locations/{}", spare.id))
        .acting_as(&admin)
        .from("/settings/storage-locations")
        .await
        .assert_redirect_back_with_errors(&["location"]);

    Ok(())
}

#[laravel::test]
async fn editors_cannot_manage_storage(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.get("/settings/storage-locations")
        .acting_as(&editor)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_see_every_location_without_its_secret(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let local = create!(StorageLocation::factory() { name: "Local storage" }).await?;
    Asset::factory().on(&local).create().await?;
    create!(StorageLocation {
        organization_id: Organization::DEFAULT_ID,
        name: "Archive bucket",
        driver: Driver::S3,
        settings: (StorageSettings {
            bucket: Some("archive".to_owned()),
            region: Some("eu-west-1".to_owned()),
            ..StorageSettings::default()
        }),
        credentials: (S3Credentials {
            access_key_id: "AKIAEXAMPLE".to_owned(),
            secret_access_key: "hidden".to_owned()
        }),
        is_default: false,
    })
    .await?;

    let response = app.get("/settings/storage-locations").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Storage")
        .has_count("locations", 2);
    assert!(
        !response.text().contains("hidden"),
        "the secret key never reaches the page"
    );
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn organization_admins_cannot_point_storage_at_the_server(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let local = crate::storage().await?;

    app.post("/settings/storage-locations")
        .acting_as(&admin)
        .from("/settings/storage-locations")
        .form([("name", "Sneaky"), ("driver", "local"), ("root", "/etc")])
        .await
        .assert_redirect_back_with_errors(&["driver"]);
    app.put(format!("/settings/storage-locations/{}", local.id))
        .acting_as(&admin)
        .from("/settings/storage-locations")
        .form([("name", "Sneaky"), ("driver", "local"), ("root", "/etc")])
        .await
        .assert_redirect_back_with_errors(&["driver"]);
    app.put(format!("/settings/storage-locations/{}", local.id))
        .acting_as(&admin)
        .form([
            ("name", "Renamed"),
            ("driver", "local"),
            ("root", local.settings.root.as_deref().unwrap()),
        ])
        .await
        .assert_redirect_to("/settings/storage-locations");

    Ok(())
}

#[laravel::test]
async fn other_organizations_storage_is_out_of_reach(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let elsewhere = Organization::factory().create().await?;
    let theirs = create!(StorageLocation::factory() { organization_id: elsewhere.id, is_default: false }).await?;

    app.get("/settings/storage-locations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("locations", 0);
    app.delete(format!("/settings/storage-locations/{}", theirs.id))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.assert_model_exists(&theirs).await;

    Ok(())
}
