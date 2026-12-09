use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{ApiKey, User};
use crate::support::tokens;

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiKey {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let keys = ApiKey::query()
        .filter(ApiKey::user_id.eq(user.id))
        .latest(ApiKey::created_at)
        .get()
        .await?;

    Ok(inertia::render("Settings/ApiKeys", props! { keys }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewApiKey>,
) -> laravel::Result<Redirect> {
    let token = ApiKey::generate_token();
    create!(ApiKey {
        user_id: user.id,
        name: &form.name,
        prefix: &token[..12],
        token_hash: tokens::hash(&token),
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
