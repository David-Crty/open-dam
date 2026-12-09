use app::mail::InvitationMail;
use app::models::{Invitation, Role, User};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_invite_people_by_email(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let mail = mail::fake();

    app.post("/settings/invitations")
        .acting_as(&admin)
        .form([("email", "New.Person@example.com"), ("role", "editor")])
        .await
        .assert_redirect_to("/settings/users");

    let invitation = Invitation::first_where(Invitation::email.eq("new.person@example.com"))
        .await?
        .expect("the invitation exists");
    assert_eq!(invitation.role, Role::Editor);
    mail.assert_queued_where::<InvitationMail>(|queued| {
        queued.has_to("new.person@example.com") && queued.mailable().url.contains("/invitations/")
    });

    Ok(())
}

#[laravel::test]
async fn people_already_on_the_team_cannot_be_invited(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let viewer = crate::viewer().await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .from("/settings/users")
        .form([("email", viewer.email.as_str()), ("role", "editor")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn editors_cannot_invite(app: Application) -> laravel::Result<()> {
    let editor = crate::editor().await?;

    app.post("/settings/invitations")
        .acting_as(&editor)
        .form([("email", "someone@example.com"), ("role", "admin")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn accepting_an_invitation_creates_the_account(app: Application) -> laravel::Result<()> {
    crate::admin().await?;
    let invitation = Invitation::factory().for_token("secret-token").create().await?;

    let response = app.get("/invitations/secret-token").await;
    response
        .assert_inertia()
        .component("Invitations/Accept")
        .equals("email", invitation.email.as_str());
    crate::export_page_fixture(&response, "default");

    app.post("/invitations/secret-token")
        .form([
            ("name", "Grace"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/library")
        .assert_authenticated();

    let user = User::first_where(User::email.eq(&invitation.email))
        .await?
        .expect("the user exists");
    assert_eq!(user.role, Role::Editor);
    assert!(Invitation::find_or_fail(invitation.id).await?.accepted_at.is_some());
    app.get("/invitations/secret-token").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn expired_invitations_cannot_be_accepted(app: Application) -> laravel::Result<()> {
    crate::admin().await?;
    Invitation::factory().for_token("old-token").create().await?;

    app.travel(8.days());

    app.get("/invitations/old-token").await.assert_not_found();

    Ok(())
}
