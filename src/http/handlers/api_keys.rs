use laravel::db::Json as JsonColumn;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{ApiKey, Organization, Permission, User};
use crate::support::tokens;

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiKey {
    #[validate(required, max_length(255))]
    name: String,
    #[serde(default)]
    full_access: bool,
    #[serde(default)]
    #[validate(max_items(20))]
    scopes: Vec<Permission>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let organization_id = Organization::current_id()?;
    let keys = ApiKey::query()
        .filter(ApiKey::user_id.eq(user.id) & ApiKey::organization_id.eq(organization_id))
        .latest(ApiKey::created_at)
        .get()
        .await?;
    let granted = user.permissions_in(organization_id).await?;

    Ok(inertia::render(
        "Settings/ApiKeys",
        props! { keys, permissions => Permission::catalogue(), granted },
    ))
}

/// Creates a key for the current organization, with full access or limited to some of the user's permissions.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewApiKey>,
) -> laravel::Result<Redirect> {
    let organization_id = Organization::current_id()?;
    let scopes = if form.full_access {
        None
    } else {
        if form.scopes.is_empty() {
            invalid!(scopes => "Choose what the key may do, or give it full access.");
        }
        let granted = user.permissions_in(organization_id).await?;
        if form.scopes.iter().any(|scope| !granted.contains(scope)) {
            invalid!(scopes => "A key can't do more than you can.");
        }
        Some(JsonColumn(form.scopes))
    };

    let token = ApiKey::generate_token();
    create!(ApiKey {
        user_id: user.id,
        organization_id,
        name: &form.name,
        prefix: &token[..12],
        token_hash: tokens::hash(&token),
        scopes,
    })
    .await?;
    inertia::flash("api_key", token)?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, key: ApiKey) -> laravel::Result<Redirect> {
    laravel::abort_if(key.user_id != user.id, 404)?;

    key.delete().await?;
    inertia::flash("toast", "API key revoked.")?;

    Ok(redirect!(index))
}
