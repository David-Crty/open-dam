use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Editor,
    Viewer,
}

impl Role {
    pub fn can_edit(self) -> bool {
        matches!(self, Role::Admin | Role::Editor)
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub role: Role,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    pub fn can_edit(&self) -> bool {
        self.role.can_edit()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// Abilities that belong to administrators: managing people, storage, and settings.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn administer(user: &User) -> bool {
        user.is_admin()
    }
}

/// Abilities that let editors change the library: uploading, organizing, and sharing assets.
pub struct LibraryPolicy;

#[policy]
impl LibraryPolicy {
    pub fn edit(user: &User) -> bool {
        user.can_edit()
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
        self.state(|user, _| user.role(Role::Admin))
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.role(Role::Editor))
    }

    pub fn viewer(self) -> Self {
        self.state(|user, _| user.role(Role::Viewer))
    }
}
