use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Invitation, Organization, Permission, RoleSummary, User, find_role};

#[laravel::input]
#[validate(authorize(Permission::ManageMembers))]
pub struct RoleChange {
    #[validate(required, max_length(64))]
    role: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ManageMembers, ()).await?;

    let organization = Organization::current().await?;
    let members = organization
        .members()
        .await?
        .into_iter()
        .map(|(member, role)| json!({ "id": member.id, "name": member.name, "email": member.email, "role": role }))
        .collect::<Vec<_>>();
    let invitations = Invitation::query()
        .filter(Invitation::organization_id.eq(organization.id) & Invitation::is_pending())
        .latest(Invitation::created_at)
        .get()
        .await?;

    Ok(inertia::render(
        "Settings/Members",
        props! { members, invitations, roles => RoleSummary::all().await? },
    ))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    member: User,
    Valid(form): Valid<RoleChange>,
) -> laravel::Result<Redirect> {
    let organization_id = Organization::current_id()?;
    member.role_in(organization_id).await?.or_abort(404)?;
    if member.id == admin.id {
        invalid!(role => "You can't change your own role.");
    }
    let Some(role) = find_role(&form.role).await? else {
        invalid!(role => "Choose one of the roles.");
    };

    member.join(organization_id, &role).await?;
    inertia::flash("toast", format!("{} is now {}.", member.name, role.name))?;

    Ok(redirect!(index))
}

/// Removes someone from the organization, deleting their account when it was their only one.
///
/// Super admins keep their account: they reach every organization anyway.
pub async fn destroy(Authenticated(admin): Authenticated<User>, member: User) -> laravel::Result<Redirect> {
    admin.authorize(Permission::ManageMembers, ()).await?;
    laravel::abort_if(member.id == admin.id, 422)?;
    let organization_id = Organization::current_id()?;
    member.role_in(organization_id).await?.or_abort(404)?;

    let name = member.name.clone();
    let elsewhere = Organization::available_to(&member)
        .await?
        .iter()
        .any(|organization| organization.id != organization_id);
    if elsewhere || member.is_super_admin {
        member.leave(organization_id).await?;
    } else {
        member.delete().await?;
    }
    inertia::flash("toast", format!("{name} no longer has access."))?;

    Ok(redirect!(index))
}
