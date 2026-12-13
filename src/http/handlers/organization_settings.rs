use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::models::{InstanceSettings, Organization, OrganizationSettings, Permission, User};

/// The current organization's settings, as saved, with the instance limits they must stay within.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ManageSettings, ()).await?;

    let organization = Organization::current().await?;
    let instance = InstanceSettings::current().await?;

    Ok(inertia::render(
        "Settings/General",
        props! {
            settings => organization.settings,
            signing_secret => organization.signing_secret.as_str(),
            limits => json!({
                "max_upload_mb": instance.max_upload_mb,
                "dynamic_images": instance.dynamic_images,
            }),
        },
    ))
}

pub async fn update(Valid(settings): Valid<OrganizationSettings>) -> laravel::Result<Redirect> {
    let instance = InstanceSettings::current().await?;
    let mut errors = InvalidInput::new();
    if settings.max_upload_mb > instance.max_upload_mb {
        let message = format!("The server accepts files of up to {} MB.", instance.max_upload_mb);
        errors.add("max_upload_mb", message);
    }
    if settings.dynamic_images && !instance.dynamic_images {
        errors.add(
            "dynamic_images",
            "A super admin must allow Dynamic Image Transformation first.",
        );
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut organization = Organization::current().await?;
    update!(organization { settings }).await?;
    inertia::flash("toast", "Settings saved.")?;

    Ok(redirect!(show))
}
