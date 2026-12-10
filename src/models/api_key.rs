use laravel::context;
use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Owned, Permission, User};

/// A personal key that authenticates API requests as its user, in one organization.
///
/// A key without scopes has every permission its user has there; scopes narrow that further.
#[model]
pub struct ApiKey {
    pub id: u64,
    pub user_id: u64,
    pub organization_id: u64,
    pub name: String,
    pub prefix: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Option<Json<Vec<Permission>>>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

const CURRENT_SCOPES: &str = "api_key_scopes";

impl ApiKey {
    pub const TOKEN_PREFIX: &str = "odam_";

    pub fn generate_token() -> String {
        format!("{}{}", Self::TOKEN_PREFIX, laravel::str::random(40))
    }

    /// Limits the rest of the request to what this key's scopes allow.
    pub fn restrict_request(&self) {
        if let Some(scopes) = &self.scopes {
            context::add_hidden(CURRENT_SCOPES, &scopes.0);
        }
    }

    /// The scopes of the key the request authenticated with, when it has any.
    pub fn current_scopes() -> Option<Vec<Permission>> {
        context::get_hidden(CURRENT_SCOPES)
    }
}

impl Owned for ApiKey {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}
