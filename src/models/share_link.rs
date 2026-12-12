use laravel::db::Condition;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Asset, Folder, Organization, Owned, User};

/// A public link to one asset or one folder, optionally protected by a password or an expiry.
#[model]
pub struct ShareLink {
    pub id: u64,
    pub organization_id: u64,
    #[serde(skip)]
    pub token: String,
    pub name: String,
    pub asset_id: Option<u64>,
    pub folder_id: Option<u64>,
    pub created_by: Option<u64>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[default]
    pub allow_download: bool,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub view_count: u64,
    pub last_viewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub asset: BelongsTo<Option<Asset>>,
    #[belongs_to]
    pub folder: BelongsTo<Option<Folder>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
}

impl ShareLink {
    pub fn generate_token() -> String {
        laravel::str::random(32)
    }

    /// Links that still open: no expiry, or one still ahead.
    pub fn active() -> Condition {
        ShareLink::expires_at.is_null() | ShareLink::expires_at.gt(laravel::now().timestamp())
    }

    pub fn expired() -> Condition {
        ShareLink::expires_at.le(laravel::now().timestamp())
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
    }

    pub fn has_password(&self) -> bool {
        self.password.is_some()
    }

    pub fn url(&self) -> String {
        format!("{}/s/{}", laravel::config().app.url.trim_end_matches('/'), self.token)
    }
}

impl Owned for ShareLink {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(ShareLink)]
pub struct ShareLinkFactory;

impl ShareLinkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ShareLink> {
        create!(ShareLink {
            organization_id: Organization::DEFAULT_ID,
            token: ShareLink::generate_token(),
            name: fake.sentence(),
        })
    }
}
