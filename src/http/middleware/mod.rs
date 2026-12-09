mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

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
