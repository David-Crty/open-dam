use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_log_in_with_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "secret-password" }).await?;

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/library")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com", password: "secret-password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", "ada@example.com"), ("password", "nope")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_log_out(app: Application) -> laravel::Result<()> {
    let user = crate::viewer().await?;

    app.delete("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_login_page_renders(app: Application) -> laravel::Result<()> {
    crate::admin().await?;

    let response = app.get("/login").await;

    response.assert_ok().assert_inertia().component("Auth/Login");
    crate::export_page_fixture(&response, "default");

    Ok(())
}
