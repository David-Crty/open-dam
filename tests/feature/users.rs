use app::models::{Invitation, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_team(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { name: "Ada Admin", email: "ada@example.com" }).await?;
    create!(User::factory().viewer() { name: "Vic Viewer", email: "vic@example.com" }).await?;
    create!(Invitation::factory() { email: "new@example.com", role: Role::Editor }).await?;

    let response = app.get("/settings/users").acting_as(&admin).await;

    response
        .assert_inertia()
        .component("Settings/Users")
        .has_count("users", 2)
        .has_count("invitations", 1);
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_the_team(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;
    let viewer = crate::viewer().await?;

    app.get("/settings/users").acting_as(&editor).await.assert_forbidden();
    app.patch(format!("/settings/users/{}", viewer.id))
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

    app.patch(format!("/settings/users/{}", viewer.id))
        .acting_as(&admin)
        .form([("role", "editor")])
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(viewer.id).await?.role, Role::Editor);

    app.patch(format!("/settings/users/{}", admin.id))
        .acting_as(&admin)
        .from("/settings/users")
        .form([("role", "viewer")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    Ok(())
}

#[laravel::test]
async fn admins_remove_others_but_not_themselves(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let viewer = crate::viewer().await?;

    app.delete(format!("/settings/users/{}", viewer.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_model_missing(&viewer).await;

    app.delete(format!("/settings/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();

    Ok(())
}
