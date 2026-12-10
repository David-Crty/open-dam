use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{InstanceSettings, SuperAdminPolicy, User};

/// The settings every organization works within, for super admins.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SuperAdminPolicy::administer, ()).await?;

    Ok(inertia::render(
        "Settings/Instance",
        props! { settings => InstanceSettings::current().await? },
    ))
}

pub async fn update(Valid(settings): Valid<InstanceSettings>) -> laravel::Result<Redirect> {
    settings.save().await?;
    inertia::flash("toast", "Instance settings saved.")?;

    Ok(redirect!(show))
}
