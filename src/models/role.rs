use std::collections::BTreeSet;

use laravel::auth::{Ability, Access};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Organization, User};

/// A set of permissions, defined once and assigned to users per organization.
pub type Role = spatie_permission::TeamRole;

pub type Registrar = spatie_permission::Registrar<Role>;

/// The permission namespace every grant lives in; API keys act as their user, so they share it.
pub const GUARD: &str = "web";

pub async fn registrar() -> laravel::Result<laravel::container::Inject<Registrar>> {
    laravel::resolve::<Registrar>().await
}

/// The roles every installation has. Their permissions are fixed and they can't be deleted.
pub const BUILT_IN_ROLES: [&str; 3] = ["admin", "editor", "viewer"];

pub fn is_built_in(name: &str) -> bool {
    BUILT_IN_ROLES
        .iter()
        .any(|built_in| built_in.eq_ignore_ascii_case(name))
}

/// Finds a role by its name.
pub async fn find_role(name: &str) -> laravel::Result<Option<Role>> {
    Role::query()
        .filter(Role::name.eq(name) & Role::guard_name.eq(GUARD) & Role::team_id.is_null())
        .first()
        .await
}

/// The catalogue of permissions that roles combine and API keys are scoped to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    ViewAssets,
    UploadAssets,
    EditAssets,
    DeleteAssets,
    ManageFolders,
    ManagePresets,
    ShareAssets,
    ManageStorage,
    ManageMembers,
    ManageSettings,
    FetchImages,
}

impl Permission {
    pub const ALL: [Permission; 11] = [
        Permission::ViewAssets,
        Permission::UploadAssets,
        Permission::EditAssets,
        Permission::DeleteAssets,
        Permission::ManageFolders,
        Permission::ManagePresets,
        Permission::ShareAssets,
        Permission::ManageStorage,
        Permission::ManageMembers,
        Permission::ManageSettings,
        Permission::FetchImages,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Permission::ViewAssets => "view-assets",
            Permission::UploadAssets => "upload-assets",
            Permission::EditAssets => "edit-assets",
            Permission::DeleteAssets => "delete-assets",
            Permission::ManageFolders => "manage-folders",
            Permission::ManagePresets => "manage-presets",
            Permission::ShareAssets => "share-assets",
            Permission::FetchImages => "fetch-images",
            Permission::ManageStorage => "manage-storage",
            Permission::ManageMembers => "manage-members",
            Permission::ManageSettings => "manage-settings",
        }
    }

    pub fn from_name(name: &str) -> Option<Permission> {
        Self::ALL.into_iter().find(|permission| permission.name() == name)
    }

    fn label(self) -> &'static str {
        match self {
            Permission::ViewAssets => "View assets",
            Permission::UploadAssets => "Upload assets",
            Permission::EditAssets => "Edit assets",
            Permission::DeleteAssets => "Delete assets",
            Permission::ManageFolders => "Manage folders",
            Permission::ManagePresets => "Manage presets",
            Permission::ShareAssets => "Share assets",
            Permission::FetchImages => "Fetch dynamic images",
            Permission::ManageStorage => "Manage storage",
            Permission::ManageMembers => "Manage members",
            Permission::ManageSettings => "Manage settings",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Permission::ViewAssets => "Browse, search, and download assets, presets, and share links.",
            Permission::UploadAssets => "Upload new assets.",
            Permission::EditAssets => "Edit titles, descriptions, and tags, and move assets between folders.",
            Permission::DeleteAssets => "Move assets to the trash, restore them, and delete them for good.",
            Permission::ManageFolders => "Create, rename, move, and delete folders, and change their visibility.",
            Permission::ManagePresets => "Create, edit, and delete transformation presets.",
            Permission::ShareAssets => "Create and revoke share links.",
            Permission::FetchImages => {
                "Build Dynamic Image Transformation URLs, which fetch images from S3 buckets, public URLs, \
                 and the server's source directory."
            }
            Permission::ManageStorage => "Add, edit, and remove the organization's storage locations.",
            Permission::ManageMembers => "Invite people, change their roles, and remove them.",
            Permission::ManageSettings => {
                "Change the organization's settings: default visibility, URL signing, upload size, trash \
                 retention, and dynamic images."
            }
        }
    }

    fn group(self) -> &'static str {
        match self {
            Permission::ManageStorage | Permission::ManageMembers | Permission::ManageSettings => "Administration",
            _ => "Library",
        }
    }

    /// The catalogue as the role and API key forms list it.
    pub fn catalogue() -> Vec<Value> {
        Self::ALL
            .into_iter()
            .map(|permission| {
                json!({
                    "name": permission,
                    "label": permission.label(),
                    "description": permission.description(),
                    "group": permission.group(),
                })
            })
            .collect()
    }
}

/// A role with its permissions, as the role pages and pickers show it.
#[derive(Clone, Debug, Serialize)]
pub struct RoleSummary {
    pub id: i64,
    pub name: String,
    pub built_in: bool,
    pub permissions: BTreeSet<Permission>,
}

impl RoleSummary {
    pub async fn of(role: &Role) -> laravel::Result<Self> {
        let permissions = registrar()
            .await?
            .role(role)
            .await?
            .permissions()
            .await?
            .iter()
            .filter_map(|permission| Permission::from_name(&permission.name))
            .collect();

        Ok(Self {
            id: role.id,
            name: role.name.clone(),
            built_in: is_built_in(&role.name),
            permissions,
        })
    }

    /// Every role, built-in ones first.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let roles = Role::query()
            .filter(Role::guard_name.eq(GUARD) & Role::team_id.is_null())
            .order_by(Role::id)
            .get()
            .await?;

        let mut summaries = Vec::with_capacity(roles.len());
        for role in &roles {
            summaries.push(Self::of(role).await?);
        }
        summaries.sort_by_key(|summary| !summary.built_in);

        Ok(summaries)
    }
}

/// A record that belongs to one organization.
pub trait Owned {
    fn organization_id(&self) -> u64;
}

impl Ability<User, (), ()> for Permission {
    async fn check(self, user: Option<&User>, _: ()) -> laravel::Result<Access> {
        let Some(user) = user else {
            return Ok(false.into());
        };

        Ok(user.can_in_current(self).await?.into())
    }
}

/// Checks the permission against a record, which must belong to the current organization.
///
/// Forms can't infer the record's type through `route(..)`, so they check the permission alone and
/// their handlers check the record.
impl<'a, T: Owned + Sync> Ability<User, &'a T, ()> for Permission {
    async fn check(self, user: Option<&User>, record: &'a T) -> laravel::Result<Access> {
        if record.organization_id() != Organization::current_id()? {
            return Ok(Access::deny_as_not_found());
        }

        Ability::<User, (), ()>::check(self, user, ()).await
    }
}
