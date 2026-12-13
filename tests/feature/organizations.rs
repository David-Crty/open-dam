use app::models::{Asset, Organization, StorageLocation, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn super_admins_list_organizations(app: Application) -> laravel::Result<()> {
    let admin = User::factory().super_admin().admin().create().await?;
    create!(Organization::factory() { name: "Acme" }).await?;
    Asset::factory().create().await?;

    let response = app.get("/settings/organizations").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Organizations")
        .has_count("organizations", 2)
        .equals("organizations.0.name", "Default")
        .equals("organizations.0.members_count", 1)
        .equals("organizations.0.assets_count", 1);
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn organization_admins_cannot_manage_organizations(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.get("/settings/organizations")
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.post("/settings/organizations")
        .acting_as(&admin)
        .form([("name", "Mine")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn new_organizations_get_their_own_storage_and_signing_secret(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    app.post("/settings/organizations")
        .acting_as(&admin)
        .form([("name", "Acme")])
        .await
        .assert_redirect_to("/settings/organizations");

    let acme = Organization::first_where(Organization::name.eq("Acme")).await?.unwrap();
    let storage = StorageLocation::default_for(acme.id).await?.expect("Acme has storage");
    assert_eq!(
        storage.settings.root,
        Some(format!("storage/app/organizations/{}", acme.id))
    );
    let default = Organization::find_or_fail(Organization::DEFAULT_ID).await?;
    assert_eq!(acme.signing_secret.len(), 40);
    assert_eq!(default.signing_secret.len(), 40);
    assert_ne!(acme.signing_secret.as_str(), default.signing_secret.as_str());

    Ok(())
}

#[laravel::test]
async fn super_admins_switch_into_any_organization(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    let acme = create!(Organization::factory() { name: "Acme" }).await?;

    let response = app
        .put("/current-organization")
        .acting_as(&admin)
        .form([("organization_id", acme.id.to_string())])
        .await;
    response.assert_redirect_to("/library");

    app.get("/library")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("auth.organization.name", "Acme")
        .has_count("auth.organizations", 2)
        .equals("auth.can.manage_members", true);

    Ok(())
}

#[laravel::test]
async fn members_switch_only_into_their_organizations(app: Application) -> laravel::Result<()> {
    let acme = create!(Organization::factory() { name: "Acme" }).await?;
    let globex = create!(Organization::factory() { name: "Globex" }).await?;
    let member = User::factory().viewer().member_of(acme.id, "editor").create().await?;

    app.put("/current-organization")
        .acting_as(&member)
        .form([("organization_id", globex.id.to_string())])
        .await
        .assert_not_found();

    let response = app
        .put("/current-organization")
        .acting_as(&member)
        .form([("organization_id", acme.id.to_string())])
        .await;
    app.get("/library")
        .acting_as(&member)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("auth.organization.name", "Acme")
        .equals("auth.role", "editor")
        .equals("auth.can.upload_assets", true);

    Ok(())
}

#[laravel::test]
async fn super_admins_rename_organizations(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    let acme = create!(Organization::factory() { name: "Acme" }).await?;

    app.put(format!("/settings/organizations/{}", acme.id))
        .acting_as(&admin)
        .form([("name", "Acme Corp")])
        .await
        .assert_redirect();

    assert_eq!(Organization::find_or_fail(acme.id).await?.name, "Acme Corp");

    Ok(())
}

#[laravel::test]
async fn deleting_an_organization_purges_everything_in_it(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    let acme = Organization::factory().create().await?;
    let member = User::factory().member_of(acme.id, "editor").create().await?;
    let location = create!(StorageLocation::factory() { organization_id: acme.id }).await?;
    let asset = create!(Asset::factory().on(&location) { organization_id: acme.id }).await?;
    location.disk()?.put(&asset.path, "original").await?;
    let ours = Asset::factory().create().await?;

    app.delete(format!("/settings/organizations/{}", acme.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/organizations");

    app.assert_database_missing("organizations", json!({ "id": acme.id }))
        .await;
    app.assert_model_missing(&asset).await;
    app.assert_model_missing(&location).await;
    assert!(location.disk()?.missing(&asset.path).await?);
    assert_eq!(member.role_in(acme.id).await?, None);
    app.assert_model_exists(&ours).await;

    Ok(())
}

#[laravel::test]
async fn the_default_organization_stays(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    app.delete(format!("/settings/organizations/{}", Organization::DEFAULT_ID))
        .acting_as(&admin)
        .from("/settings/organizations")
        .await
        .assert_redirect_back_with_errors(&["organization"]);

    Ok(())
}
