use std::collections::BTreeSet;

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use spatie_permission::{Identifier, Subject};

use crate::models::{ApiKey, GUARD, Organization, Permission, registrar};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    /// Super admins manage organizations and roles, and act as administrators in every organization.
    #[default]
    pub is_super_admin: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// The name of the user's role in an organization, if they belong to it.
    pub async fn role_in(&self, organization_id: u64) -> laravel::Result<Option<String>> {
        let registrar = registrar().await?;
        let roles = registrar.user(self.subject(organization_id))?.roles().await?;

        Ok(roles.into_iter().next().map(|role| role.name))
    }

    /// Gives the user this role in an organization, replacing any role they had there.
    pub async fn join(&self, organization_id: u64, role: impl Into<Identifier>) -> laravel::Result<()> {
        let registrar = registrar().await?;
        registrar.user(self.subject(organization_id))?.sync_roles([role]).await
    }

    /// Removes the user from an organization, revoking the API keys they made for it.
    pub async fn leave(&self, organization_id: u64) -> laravel::Result<()> {
        let registrar = registrar().await?;
        registrar
            .user(self.subject(organization_id))?
            .sync_roles(Vec::<Identifier>::new())
            .await?;
        ApiKey::query()
            .filter(ApiKey::user_id.eq(self.id) & ApiKey::organization_id.eq(organization_id))
            .delete()
            .await?;

        Ok(())
    }

    /// What the user may do in an organization through their role there.
    pub async fn permissions_in(&self, organization_id: u64) -> laravel::Result<BTreeSet<Permission>> {
        if self.is_super_admin {
            return Ok(Permission::ALL.into_iter().collect());
        }

        let registrar = registrar().await?;
        let permissions = registrar
            .user(self.subject(organization_id))?
            .get_all_permissions()
            .await?;

        Ok(permissions
            .iter()
            .filter_map(|permission| Permission::from_name(&permission.name))
            .collect())
    }

    /// What the user may do in the current organization, narrowed by the API key's scopes.
    pub async fn current_permissions(&self) -> laravel::Result<BTreeSet<Permission>> {
        let organization_id = Organization::current_id()?;
        let mut permissions = granted(self.id, organization_id).await?;
        if let Some(scopes) = ApiKey::current_scopes() {
            permissions.retain(|permission| scopes.contains(permission));
        }

        Ok(permissions)
    }

    pub async fn can_in_current(&self, permission: Permission) -> laravel::Result<bool> {
        Ok(self.current_permissions().await?.contains(&permission))
    }

    fn subject(&self, organization_id: u64) -> Subject {
        Subject::for_model(self, GUARD).for_team(organization_id)
    }
}

#[laravel::once]
async fn granted(user_id: u64, organization_id: u64) -> laravel::Result<BTreeSet<Permission>> {
    User::find_or_fail(user_id).await?.permissions_in(organization_id).await
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// Abilities that span organizations: creating and deleting them, and defining roles.
pub struct SuperAdminPolicy;

#[policy]
impl SuperAdminPolicy {
    pub fn administer(user: &User) -> bool {
        user.is_super_admin
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.member_of(Organization::DEFAULT_ID, "admin")
    }

    pub fn editor(self) -> Self {
        self.member_of(Organization::DEFAULT_ID, "editor")
    }

    pub fn viewer(self) -> Self {
        self.member_of(Organization::DEFAULT_ID, "viewer")
    }

    pub fn super_admin(self) -> Self {
        self.state(|user, _| user.is_super_admin(true))
    }

    pub fn member_of(self, organization_id: u64, role: &'static str) -> Self {
        self.after_creating(move |user| async move { user.join(organization_id, role).await })
    }
}
