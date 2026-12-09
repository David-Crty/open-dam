use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordChange {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the password, signing the user out everywhere else.
pub async fn update(auth: Auth<User>, Valid(form): Valid<PasswordChange>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    inertia::flash("toast", "Password changed.")?;

    Ok(Redirect::back())
}
