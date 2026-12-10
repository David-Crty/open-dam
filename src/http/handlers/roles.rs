use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{
    GUARD, Invitation, Permission, Role, RoleSummary, SuperAdminPolicy, User, find_role, is_built_in, registrar,
};

#[laravel::input]
#[validate(authorize(SuperAdminPolicy::administer))]
pub struct NewRole {
    #[validate(required, max_length(64))]
    name: String,
    #[serde(default)]
    #[validate(max_items(20))]
    permissions: Vec<Permission>,
}

#[laravel::input]
#[validate(authorize(SuperAdminPolicy::administer))]
pub struct RolePermissions {
    #[serde(default)]
    #[validate(max_items(20))]
    permissions: Vec<Permission>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SuperAdminPolicy::administer, ()).await?;

    Ok(inertia::render(
        "Settings/Roles",
        props! { roles => RoleSummary::all().await?, permissions => Permission::catalogue() },
    ))
}

/// Defines a custom role, which every organization can then assign.
pub async fn store(Valid(form): Valid<NewRole>) -> laravel::Result<Redirect> {
    let name = form.name.trim();
    if is_built_in(name) || find_role(name).await?.is_some() {
        invalid!(name => "A role with this name already exists.");
    }

    let registrar = registrar().await?;
    let role = registrar.create_role(name, GUARD, None).await?;
    registrar
        .role(&role)
        .await?
        .sync_permissions(names(&form.permissions))
        .await?;
    inertia::flash("toast", format!("The {name} role is ready to assign."))?;

    Ok(redirect!(index))
}

pub async fn update(Params(id): Params<i64>, Valid(form): Valid<RolePermissions>) -> laravel::Result<Redirect> {
    let role = custom_role(id).await?;

    registrar()
        .await?
        .role(&role)
        .await?
        .sync_permissions(names(&form.permissions))
        .await?;
    inertia::flash("toast", format!("The {} role is saved.", role.name))?;

    Ok(redirect!(index))
}

/// Deletes a custom role nobody has and no pending invitation offers.
pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.authorize(SuperAdminPolicy::administer, ()).await?;
    let role = custom_role(id).await?;

    let assigned = db::table("model_has_roles")
        .filter(col("role_id").eq(role.id))
        .exists()
        .await?;
    let offered = Invitation::query()
        .filter(Invitation::role.eq(&role.name) & Invitation::is_pending())
        .exists()
        .await?;
    if assigned || offered {
        invalid!(role => "Give its members and pending invitations another role first.");
    }

    registrar().await?.delete_role(&role).await?;
    inertia::flash("toast", format!("The {} role is deleted.", role.name))?;

    Ok(redirect!(index))
}

/// Finds a role that isn't built in, the only kind that can change.
async fn custom_role(id: i64) -> laravel::Result<Role> {
    let role = Role::query()
        .filter(Role::id.eq(id) & Role::guard_name.eq(GUARD) & Role::team_id.is_null())
        .first_or_fail()
        .await?;
    if is_built_in(&role.name) {
        invalid!(role => "Built-in roles can't change.");
    }

    Ok(role)
}

fn names(permissions: &[Permission]) -> Vec<&'static str> {
    permissions.iter().map(|permission| permission.name()).collect()
}
