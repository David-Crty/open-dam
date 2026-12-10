use app::mail::InvitationMail;
use app::models::{Invitation, Organization, User};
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
        .assert_redirect_to("/settings/members");

    let invitation = Invitation::first_where(Invitation::email.eq("new.person@example.com"))
        .await?
        .expect("the invitation exists");
    assert_eq!(invitation.role, "editor");
    assert_eq!(invitation.organization_id, Organization::DEFAULT_ID);
    mail.assert_queued_where::<InvitationMail>(|queued| {
        queued.has_to("new.person@example.com")
            && queued.mailable().url.contains("/invitations/")
            && queued.mailable().organization == "Default"
    });

    Ok(())
}

#[laravel::test]
async fn people_with_an_account_join_right_away(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let elsewhere = Organization::factory().create().await?;
    let someone = User::factory().member_of(elsewhere.id, "admin").create().await?;
    let mail = mail::fake();

    app.post("/settings/invitations")
        .acting_as(&admin)
        .form([("email", someone.email.as_str()), ("role", "viewer")])
        .await
        .assert_redirect_to("/settings/members");

    assert_eq!(
        someone.role_in(Organization::DEFAULT_ID).await?.as_deref(),
        Some("viewer")
    );
    assert_eq!(someone.role_in(elsewhere.id).await?.as_deref(), Some("admin"));
    mail.assert_queued_times::<InvitationMail>(0);

    Ok(())
}

#[laravel::test]
async fn members_cannot_be_invited_again(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;
    let viewer = crate::viewer().await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .from("/settings/members")
        .form([("email", viewer.email.as_str()), ("role", "editor")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn invitations_need_an_existing_role(app: Application) -> laravel::Result<()> {
    let admin = crate::admin().await?;

    app.post("/settings/invitations")
        .acting_as(&admin)
        .from("/settings/members")
        .form([("email", "someone@example.com"), ("role", "owner")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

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
async fn accepting_an_invitation_creates_the_account_in_its_organization(app: Application) -> laravel::Result<()> {
    crate::admin().await?;
    let organization = Organization::factory().create().await?;
    let invitation = app::models::Invitation::factory()
        .for_token("secret-token")
        .state(move |invitation, _| invitation.organization_id(organization.id))
        .create()
        .await?;

    let response = app.get("/invitations/secret-token").await;
    response
        .assert_inertia()
        .component("Invitations/Accept")
        .equals("email", invitation.email.as_str())
        .equals("organization", organization.name.as_str());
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
    assert_eq!(user.role_in(organization.id).await?.as_deref(), Some("editor"));
    assert_eq!(user.role_in(Organization::DEFAULT_ID).await?, None);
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
