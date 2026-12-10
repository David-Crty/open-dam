use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::models::{Organization, Permission, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let auth = match &user {
            Some(user) => Some(auth(user).await?),
            None => None,
        };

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

/// The user, where they're working, and what they may do there, as every page needs them.
async fn auth(user: &User) -> laravel::Result<Value> {
    let current = Organization::current().await?;
    let granted = user.current_permissions().await?;
    let mut can: Map<String, Value> = Permission::ALL
        .into_iter()
        .map(|permission| {
            (
                permission.name().replace('-', "_"),
                granted.contains(&permission).into(),
            )
        })
        .collect();
    can.insert("administer".to_owned(), user.is_super_admin.into());
    let organizations: Vec<Value> = Organization::available_to(user)
        .await?
        .into_iter()
        .map(|organization| json!({ "id": organization.id, "name": organization.name }))
        .collect();

    Ok(json!({
        "user": { "id": user.id, "name": user.name, "email": user.email, "is_super_admin": user.is_super_admin },
        "role": user.role_in(current.id).await?,
        "can": can,
        "organization": { "id": current.id, "name": current.name },
        "organizations": organizations,
    }))
}
