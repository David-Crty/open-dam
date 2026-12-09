use app::models::{Role, StorageLocation, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn visitors_are_sent_to_setup_until_an_admin_exists(app: Application) {
    app.get("/login").await.assert_redirect_to("/setup");

    let response = app.get("/setup").await;
    response.assert_ok().assert_inertia().component("Setup/Create");
    crate::export_page_fixture(&response, "default");
}

#[laravel::test]
async fn setup_creates_the_first_administrator_and_local_storage(app: Application) -> laravel::Result<()> {
    app.post("/setup")
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/library")
        .assert_authenticated();

    let admin = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the admin exists");
    assert_eq!(admin.role, Role::Admin);
    assert!(StorageLocation::default_location().await?.is_some());

    Ok(())
}

#[laravel::test]
async fn setup_is_gone_once_installed(app: Application) -> laravel::Result<()> {
    crate::admin().await?;

    app.get("/setup").await.assert_not_found();
    app.post("/setup")
        .form([
            ("name", "Mallory"),
            ("email", "mallory@example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_not_found();
    app.assert_database_missing("users", json!({ "email": "mallory@example.com" }))
        .await;

    Ok(())
}
