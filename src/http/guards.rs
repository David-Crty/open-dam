use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ApiKey, Organization, User};
use crate::support::tokens;

/// Authenticates API requests by an `Authorization: Bearer odam_...` key, in the key's organization.
#[singleton]
pub struct ApiKeys;

impl RequestGuard for ApiKeys {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };
        if !token.starts_with(ApiKey::TOKEN_PREFIX) {
            return Ok(None);
        }

        let Some(mut key) = ApiKey::first_where(ApiKey::token_hash.eq(tokens::hash(token))).await? else {
            return Ok(None);
        };
        let active = Organization::query()
            .filter(Organization::id.eq(key.organization_id) & Organization::is_active())
            .exists()
            .await?;
        if !active {
            return Ok(None);
        }

        let stale = key
            .last_used_at
            .is_none_or(|used| used < laravel::now().timestamp() - laravel::time::ToSpan::minutes(1));
        if stale {
            update!(key {
                last_used_at: laravel::now()
            })
            .await?;
        }

        Organization::enter(key.organization_id);
        key.restrict_request();

        User::find(key.user_id).await
    }
}
