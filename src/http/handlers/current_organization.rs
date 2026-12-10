use laravel::prelude::*;

use crate::http::handlers::library;
use crate::http::middleware::CURRENT_ORGANIZATION;
use crate::models::{Organization, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Switch {
    organization_id: u64,
}

/// Switches the organization the session works in.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<Switch>,
) -> laravel::Result<Redirect> {
    let available = Organization::available_to(&user)
        .await?
        .iter()
        .any(|organization| organization.id == form.organization_id);
    laravel::abort_unless(available, 404)?;

    session.put(CURRENT_ORGANIZATION, form.organization_id);

    Ok(redirect!(library::index))
}
