use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A personal key that authenticates API requests as its user, with that user's role.
#[model]
pub struct ApiKey {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub prefix: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiKey {
    pub const TOKEN_PREFIX: &str = "odam_";

    pub fn generate_token() -> String {
        format!("{}{}", Self::TOKEN_PREFIX, laravel::str::random(40))
    }
}
