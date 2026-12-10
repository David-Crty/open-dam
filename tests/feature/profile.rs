use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().editor() { name: "Ada Lovelace", email: "ada@example.com" }).await?;

    let response = app.get("/settings/profile").acting_as(&user).await;

    response.assert_inertia().component("Settings/Profile");
    crate::export_page_fixture(&response, "default");

    Ok(())
}

#[laravel::test]
async fn users_update_their_name_and_email(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;
    let taken = crate::viewer().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Ada"), ("email", taken.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Ada"), ("email", "ADA@example.com")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert_eq!((user.name.as_str(), user.email.as_str()), ("Ada", "ada@example.com"));

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().viewer() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("current_password", "wrong"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("new-password", &user.password).await);

    Ok(())
}
