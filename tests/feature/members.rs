use app::models::{ApiKey, Invitation, Organization, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_organizations_members(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { name: "Ada Admin", email: "ada@example.com" }).await?;
    create!(User::factory().viewer() { name: "Vic Viewer", email: "vic@example.com" }).await?;
    let elsewhere = Organization::factory().create().await?;
    User::factory().member_of(elsewhere.id, "admin").create().await?;
    create!(Invitation::factory() { email: "new@example.com", role: "editor" }).await?;

    let response = app.get("/settings/members").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Members")
        .has_count("members", 2)
        .equals("members.1.role", "viewer")
        .has_count("invitations", 1)
        .has_count("roles", 3);
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn only_member_managers_manage_members(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let viewer = crate::viewer().await?;

    app.get("/settings/members").acting_as(&editor).await.assert_forbidden();
    app.patch(format!("/settings/members/{}", viewer.id))
        .acting_as(&editor)
        .form([("role", "admin")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_change_roles_but_not_their_own(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let viewer = crate::viewer().await?;

    app.patch(format!("/settings/members/{}", viewer.id))
        .acting_as(&admin)
        .form([("role", "editor")])
        .await
        .assert_redirect();
    assert_eq!(
        viewer.role_in(Organization::DEFAULT_ID).await?.as_deref(),
        Some("editor")
    );

    app.patch(format!("/settings/members/{}", admin.id))
        .acting_as(&admin)
        .from("/settings/members")
        .form([("role", "viewer")])
        .await
        .assert_redirect_back_with_errors(&["role"]);
    app.patch(format!("/settings/members/{}", viewer.id))
        .acting_as(&admin)
        .from("/settings/members")
        .form([("role", "owner")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    Ok(())
}

#[laravel::test]
async fn people_outside_the_organization_cannot_be_changed(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let elsewhere = Organization::factory().create().await?;
    let stranger = User::factory().member_of(elsewhere.id, "viewer").create().await?;

    app.patch(format!("/settings/members/{}", stranger.id))
        .acting_as(&admin)
        .form([("role", "admin")])
        .await
        .assert_not_found();
    app.delete(format!("/settings/members/{}", stranger.id))
        .acting_as(&admin)
        .await
        .assert_not_found();
    assert_eq!(stranger.role_in(elsewhere.id).await?.as_deref(), Some("viewer"));

    Ok(())
}

#[laravel::test]
async fn removing_someone_deletes_their_account_when_it_was_their_only_organization(
    app: Application,
) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let viewer = crate::viewer().await?;

    app.delete(format!("/settings/members/{}", viewer.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_model_missing(&viewer).await;

    app.delete(format!("/settings/members/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn removing_someone_keeps_their_other_organizations_and_revokes_their_keys(
    app: Application,
) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let elsewhere = Organization::factory().create().await?;
    let member = User::factory()
        .viewer()
        .member_of(elsewhere.id, "editor")
        .create()
        .await?;
    let key = crate::api::key_for(&member).await?;

    app.delete(format!("/settings/members/{}", member.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_exists(&member).await;
    assert_eq!(member.role_in(Organization::DEFAULT_ID).await?, None);
    assert_eq!(member.role_in(elsewhere.id).await?.as_deref(), Some("editor"));
    assert!(!ApiKey::query().filter(ApiKey::user_id.eq(member.id)).exists().await?);
    app.get("/api/v1/assets").token(&key).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn people_without_an_organization_are_signed_out(app: Application) -> laravel::Result<()> {
    let loner = User::factory().create().await?;

    app.get("/library")
        .acting_as(&loner)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn removing_a_super_admin_keeps_their_account(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let super_admin = User::factory().super_admin().viewer().create().await?;

    app.delete(format!("/settings/members/{}", super_admin.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_exists(&super_admin).await;
    assert_eq!(super_admin.role_in(Organization::DEFAULT_ID).await?, None);

    Ok(())
}
