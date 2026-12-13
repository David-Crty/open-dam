use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::organization_settings;
use crate::models::{Organization, Permission, User};

/// Gives the current organization a new signing secret, so URLs signed with the old one stop working.
pub async fn store(user: Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManageSettings, ()).await?;

    let mut organization = Organization::current().await?;
    update!(organization {
        signing_secret: Organization::generate_signing_secret()
    })
    .await?;
    inertia::flash("toast", "Signing secret regenerated.")?;

    Ok(redirect!(organization_settings::show))
}
