mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::{Organization, User};

pub const CURRENT_ORGANIZATION: &str = "organization_id";

/// Sends every visitor to the setup page until the first administrator exists.
#[middleware]
pub async fn ensure_installed(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.uri().path();
    let exempt = path == "/setup" || path.starts_with("/s/");

    if exempt || request.authenticated().await? || User::query().exists().await? {
        return Ok(next.run(request).await);
    }

    Ok(Redirect::to("/setup").into_response())
}

/// Works in the organization the session chose, or the user's first one, signing out people who have none.
#[middleware]
pub async fn set_current_organization(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    let organizations = Organization::available_to(&user).await?;
    let session = request.session()?;
    let chosen = session.get::<u64>(CURRENT_ORGANIZATION);
    let current = organizations
        .iter()
        .find(|organization| Some(organization.id) == chosen)
        .or_else(|| organizations.first());

    let Some(current) = current else {
        auth.logout().await?;
        session.flash(
            "status",
            "Your account no longer belongs to any organization. Ask an administrator to invite you again.",
        );
        return Ok(Redirect::to("/login").into_response());
    };

    Organization::enter(current.id);
    Ok(next.run(request).await)
}
