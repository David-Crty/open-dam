use laravel::inertia::{self, Page};
use laravel::model::update as save;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn show(_user: Authenticated<User>) -> Page {
    inertia::render("Settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    save!(user { ..form }).await?;
    inertia::flash("toast", "Profile saved.")?;

    Ok(Redirect::back())
}
