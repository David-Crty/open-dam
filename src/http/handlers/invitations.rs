use laravel::inertia;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::{invitation_acceptances, members};
use crate::mail::InvitationMail;
use crate::models::{Invitation, Organization, Permission, User, find_role};
use crate::support::tokens;

#[laravel::input]
#[validate(authorize(Permission::ManageMembers))]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, max_length(64))]
    role: String,
}

/// Invites someone into the current organization. People who already have an account join right away.
pub async fn store(
    Authenticated(inviter): Authenticated<User>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    let organization = Organization::current().await?;
    let Some(role) = find_role(&form.role).await? else {
        invalid!(role => "Choose one of the roles.");
    };

    if let Some(user) = User::first_where(User::email.eq(&form.email)).await? {
        if user.role_in(organization.id).await?.is_some() {
            invalid!(email => "This person is already a member.");
        }
        user.join(organization.id, &role).await?;
        inertia::flash("toast", format!("{} joined {}.", user.name, organization.name))?;
        return Ok(redirect!(members::index));
    }

    let pending = Invitation::query()
        .filter(Invitation::organization_id.eq(organization.id) & Invitation::email.eq(&form.email))
        .filter(Invitation::is_pending())
        .exists()
        .await?;
    if pending {
        invalid!(email => "This person already has a pending invitation.");
    }

    let token = laravel::str::random(40);
    create!(Invitation {
        organization_id: organization.id,
        email: &form.email,
        role: &role.name,
        token_hash: tokens::hash(&token),
        invited_by: inviter.id,
        expires_at: Invitation::expiry(),
    })
    .await?;

    let url = route!(invitation_acceptances::create, &token)?;
    mail::to(form.email.as_str())
        .queue(InvitationMail {
            inviter: inviter.name.clone(),
            organization: organization.name.clone(),
            url: url.clone(),
            days: Invitation::VALID_FOR_DAYS,
        })
        .await?;
    inertia::flash("invitation_url", url)?;

    Ok(redirect!(members::index))
}

pub async fn destroy(user: Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageMembers, &invitation).await?;
    invitation.delete().await?;

    Ok(redirect!(members::index))
}
