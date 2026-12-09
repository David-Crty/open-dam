use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{AdminPolicy, Invitation, Role, User};

#[laravel::input]
#[validate(authorize(AdminPolicy::administer))]
pub struct RoleChange {
    role: Role,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::administer, ()).await?;

    let users = User::query().order_by(User::name).get().await?;
    let invitations = Invitation::query()
        .filter(Invitation::accepted_at.is_null())
        .filter(Invitation::expires_at.is_future())
        .latest(Invitation::created_at)
        .get()
        .await?;

    Ok(inertia::render("Settings/Users", props! { users, invitations }))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<RoleChange>,
) -> laravel::Result<Redirect> {
    if user.id == admin.id && form.role != Role::Admin {
        invalid!(role => "You can't remove your own administrator role.");
    }

    update!(user { role: form.role }).await?;
    inertia::flash("toast", format!("{} is now {}.", user.name, role_label(form.role)))?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    admin.authorize(AdminPolicy::administer, ()).await?;
    laravel::abort_if(user.id == admin.id, 422)?;

    let name = user.name.clone();
    user.delete().await?;
    inertia::flash("toast", format!("{name} no longer has access."))?;

    Ok(redirect!(index))
}

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Admin => "an administrator",
        Role::Editor => "an editor",
        Role::Viewer => "a viewer",
    }
}
