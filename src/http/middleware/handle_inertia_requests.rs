use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let auth = user.as_ref().map(|user| {
            json!({
                "user": { "id": user.id, "name": user.name, "email": user.email, "role": user.role },
                "can": { "edit": user.can_edit(), "administer": user.is_admin() },
            })
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => auth,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
