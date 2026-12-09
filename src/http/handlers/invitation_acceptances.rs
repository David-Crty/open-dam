use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::library;
use crate::models::{Invitation, User};

#[laravel::input]
#[validate(anyone)]
pub struct Acceptance {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create(Params(token): Params<String>) -> laravel::Result<Page> {
    let invitation = Invitation::find_pending(&token).await?.or_abort(404)?;

    Ok(inertia::render(
        "Invitations/Accept",
        props! { token, email => invitation.email, role => invitation.role },
    ))
}

pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(form): Valid<Acceptance>,
) -> laravel::Result<Redirect> {
    let mut invitation = Invitation::find_pending(&token).await?.or_abort(404)?;

    if User::query().filter(User::email.eq(&invitation.email)).exists().await? {
        invalid!(name => "An account with this email address already exists.");
    }

    let user = create!(User {
        name: &form.name,
        email: &invitation.email,
        password: &form.password,
        role: invitation.role,
        email_verified_at: laravel::now(),
    })
    .await?;
    update!(invitation {
        accepted_at: laravel::now()
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(library::index))
}
