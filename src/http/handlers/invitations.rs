use laravel::inertia;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::{invitation_acceptances, users};
use crate::mail::InvitationMail;
use crate::models::{AdminPolicy, Invitation, Role, User};
use crate::support::tokens;

#[laravel::input]
#[validate(authorize(AdminPolicy::administer))]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    role: Role,
}

pub async fn store(
    Authenticated(inviter): Authenticated<User>,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    let pending = Invitation::query()
        .filter(Invitation::email.eq(&form.email))
        .filter(Invitation::accepted_at.is_null())
        .filter(Invitation::expires_at.is_future())
        .exists()
        .await?;
    if pending {
        invalid!(email => "This person already has a pending invitation.");
    }

    let token = laravel::str::random(40);
    create!(Invitation {
        email: &form.email,
        role: form.role,
        token_hash: tokens::hash(&token),
        invited_by: inviter.id,
        expires_at: Invitation::expiry(),
    })
    .await?;

    let url = route!(invitation_acceptances::create, &token)?;
    mail::to(form.email.as_str())
        .queue(InvitationMail {
            inviter: inviter.name.clone(),
            url: url.clone(),
            days: Invitation::VALID_FOR_DAYS,
        })
        .await?;
    inertia::flash("invitation_url", url)?;

    Ok(redirect!(users::index))
}

pub async fn destroy(user: Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::administer, ()).await?;
    invitation.delete().await?;

    Ok(redirect!(users::index))
}
