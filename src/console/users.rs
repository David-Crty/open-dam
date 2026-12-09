use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

const MINIMUM_LENGTH: usize = 8;

/// Set a new password for a user, such as an administrator who can no longer log in.
#[command("user:password")]
async fn reset_password(
    /// The user's email address.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("No user has the email address {email}."));
        return Ok(1);
    };

    let password = console.password("New password").required(true).await?;
    let confirmation = console.password("Repeat the new password").required(true).await?;
    if password.chars().count() < MINIMUM_LENGTH {
        console.error(format!("The password needs at least {MINIMUM_LENGTH} characters."));
        return Ok(1);
    }
    if password != confirmation {
        console.error("The passwords don't match.");
        return Ok(1);
    }

    update!(user { password: password }).await?;
    console.success(format!(
        "{} can log in with the new password. Their other sessions are signed out.",
        user.email
    ));

    Ok(0)
}
