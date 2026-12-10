use app::models::{Invitation, Organization, Permission, User, find_role};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn super_admins_see_roles_and_the_permission_catalogue(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    let response = app.get("/settings/roles").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Roles")
        .has_count("roles", 3)
        .equals("roles.0.name", "admin")
        .equals("roles.0.built_in", true)
        .has_count("roles.0.permissions", Permission::ALL.len())
        .has_count("permissions", Permission::ALL.len());
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn organization_admins_cannot_define_roles(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.get("/settings/roles").acting_as(&admin).await.assert_forbidden();
    app.post("/settings/roles")
        .acting_as(&admin)
        .json(json!({ "name": "Uploader", "permissions": ["upload-assets"] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn custom_roles_grant_exactly_their_permissions(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;

    app.post("/settings/roles")
        .acting_as(&admin)
        .json(json!({ "name": "Uploader", "permissions": ["view-assets", "upload-assets"] }))
        .await
        .assert_redirect_to("/settings/roles");
    let member = User::factory()
        .member_of(Organization::DEFAULT_ID, "Uploader")
        .create()
        .await?;
    assert_eq!(
        member
            .permissions_in(Organization::DEFAULT_ID)
            .await?
            .into_iter()
            .collect::<Vec<_>>(),
        [Permission::ViewAssets, Permission::UploadAssets]
    );

    let role = find_role("Uploader").await?.unwrap();
    app.put(format!("/settings/roles/{}", role.id))
        .acting_as(&admin)
        .json(json!({ "permissions": ["view-assets"] }))
        .await
        .assert_redirect_to("/settings/roles");
    assert_eq!(
        member
            .permissions_in(Organization::DEFAULT_ID)
            .await?
            .into_iter()
            .collect::<Vec<_>>(),
        [Permission::ViewAssets]
    );

    Ok(())
}

#[laravel::test]
async fn built_in_roles_cannot_change(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    let viewer = find_role("viewer").await?.unwrap();

    app.put(format!("/settings/roles/{}", viewer.id))
        .acting_as(&admin)
        .json(json!({ "permissions": ["manage-members"] }))
        .await
        .assert_invalid(&["role"]);
    app.delete(format!("/settings/roles/{}", viewer.id))
        .acting_as(&admin)
        .from("/settings/roles")
        .await
        .assert_redirect_back_with_errors(&["role"]);
    app.post("/settings/roles")
        .acting_as(&admin)
        .json(json!({ "name": "Admin", "permissions": [] }))
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn roles_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = crate::super_admin().await?;
    for name in ["Assigned", "Offered", "Unused"] {
        app.post("/settings/roles")
            .acting_as(&admin)
            .json(json!({ "name": name, "permissions": ["view-assets"] }))
            .await
            .assert_redirect();
    }
    User::factory()
        .member_of(Organization::DEFAULT_ID, "Assigned")
        .create()
        .await?;
    create!(Invitation::factory() { role: "Offered" }).await?;

    for name in ["Assigned", "Offered"] {
        let role = find_role(name).await?.unwrap();
        app.delete(format!("/settings/roles/{}", role.id))
            .acting_as(&admin)
            .from("/settings/roles")
            .await
            .assert_redirect_back_with_errors(&["role"]);
    }
    let unused = find_role("Unused").await?.unwrap();
    app.delete(format!("/settings/roles/{}", unused.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/roles");
    assert!(find_role("Unused").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_permission_catalogue_matches_the_seeded_permissions(_app: Application) -> laravel::Result<()> {
    let seeded = spatie_permission::Permission::query()
        .order_by(spatie_permission::Permission::id)
        .pluck(spatie_permission::Permission::name)
        .await?;

    assert_eq!(seeded, Permission::ALL.map(|permission| permission.name().to_owned()));

    Ok(())
}
