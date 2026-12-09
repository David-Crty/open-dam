use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_sets_a_new_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "forgotten" }).await?;

    app.command("user:password ADA@example.com")
        .expects_password("New password", "brand-new-password")
        .expects_password("Repeat the new password", "brand-new-password")
        .await
        .assert_successful();

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("brand-new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn it_refuses_short_or_mismatched_passwords(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "forgotten" }).await?;

    app.command("user:password ada@example.com")
        .expects_password("New password", "short")
        .expects_password("Repeat the new password", "short")
        .await
        .assert_failed();
    app.command("user:password ada@example.com")
        .expects_password("New password", "brand-new-password")
        .expects_password("Repeat the new password", "something-else")
        .await
        .assert_failed();

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("forgotten", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn it_reports_an_unknown_email(app: Application) {
    app.command("user:password nobody@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("No user has the email address nobody@example.com.");
}
