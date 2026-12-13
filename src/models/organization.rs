use laravel::context;
use laravel::crypt::Encrypted;
use laravel::db::Condition;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{GUARD, OrganizationSettings, User, registrar};

/// A separate library, with its own members, storage, folders, assets, presets, and share links.
#[model]
pub struct Organization {
    pub id: u64,
    pub name: String,
    #[default]
    pub is_default: bool,
    /// The settings as saved. `OrganizationSettings::of` gives them within the instance's limits.
    #[default]
    pub settings: OrganizationSettings,
    /// What its delivery URLs are signed with, which servers that sign their own URLs need.
    #[serde(skip)]
    pub signing_secret: Encrypted<String>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

const CURRENT: &str = "organization_id";

impl Organization {
    /// The organization the migrations create before any other, so it always has the first ID.
    pub const DEFAULT_ID: u64 = 1;

    pub fn generate_signing_secret() -> String {
        laravel::str::random(40)
    }

    pub fn is_active() -> Condition {
        Organization::deleted_at.is_null()
    }

    /// Makes the rest of the request work in this organization.
    pub fn enter(id: u64) {
        context::add_hidden(CURRENT, id);
    }

    /// The organization the request works in, chosen by the session or the API key.
    pub fn current_id() -> laravel::Result<u64> {
        context::get_hidden(CURRENT).or_abort(403)
    }

    pub async fn current() -> laravel::Result<Organization> {
        Organization::find_or_fail(Self::current_id()?).await
    }

    /// The organizations a user may work in: those they have a role in, or all of them for super admins.
    pub async fn available_to(user: &User) -> laravel::Result<Vec<Organization>> {
        available(user.id, user.is_super_admin).await
    }

    /// The organization's members, with the role each one has in it.
    pub async fn members(&self) -> laravel::Result<Vec<(User, Option<String>)>> {
        let registrar = registrar().await?;
        let team = self.id.to_string();
        let query = registrar
            .query_team(GUARD, [self.id], false, User::query())?
            .order_by(User::name);
        let scope = spatie_permission::Scope {
            guard: GUARD,
            team: Some(&team),
        };

        Ok(registrar
            .models_with_relations(&scope, query)
            .await?
            .into_iter()
            .map(|member| {
                let role = member.roles.first().map(|role| role.name.clone());
                (member.model, role)
            })
            .collect())
    }
}

#[laravel::once]
async fn available(user_id: u64, is_super_admin: bool) -> laravel::Result<Vec<Organization>> {
    let mut query = Organization::query().filter(Organization::is_active());
    if !is_super_admin {
        let user = User::find_or_fail(user_id).await?;
        query = registrar().await?.for_model(&user)?.teams(query)?;
    }

    query
        .order_by(Organization::is_default.desc())
        .order_by(Organization::name)
        .get()
        .await
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.unique().company(),
            signing_secret: Organization::generate_signing_secret(),
        })
    }
}
