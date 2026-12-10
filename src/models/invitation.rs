use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Organization, Owned};
use crate::support::tokens;

/// An invitation to join an organization with a role, named as the role is.
#[model]
pub struct Invitation {
    pub id: u64,
    pub organization_id: u64,
    pub email: String,
    pub role: String,
    #[serde(skip)]
    pub token_hash: String,
    pub invited_by: Option<u64>,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invitation {
    pub const VALID_FOR_DAYS: i64 = 7;

    pub fn expiry() -> Timestamp {
        laravel::now().timestamp() + (Self::VALID_FOR_DAYS * 24).hours()
    }

    pub fn is_pending() -> laravel::db::Condition {
        Invitation::accepted_at.is_null() & Invitation::expires_at.is_future()
    }

    /// Finds the pending invitation a token belongs to.
    pub async fn find_pending(token: &str) -> laravel::Result<Option<Invitation>> {
        Invitation::query()
            .filter(Invitation::token_hash.eq(tokens::hash(token)))
            .filter(Invitation::is_pending())
            .first()
            .await
    }
}

impl Owned for Invitation {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            organization_id: Organization::DEFAULT_ID,
            email: fake.unique().email(),
            role: "editor",
            token_hash: tokens::hash(&fake.alphanumeric(40)),
            expires_at: Invitation::expiry(),
        })
    }

    pub fn for_token(self, token: &str) -> Self {
        let hash = tokens::hash(token);
        self.state(move |invitation, _| invitation.token_hash(&hash))
    }
}
