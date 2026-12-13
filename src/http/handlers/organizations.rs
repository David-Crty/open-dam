use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions;
use crate::jobs::PurgeOrganization;
use crate::models::{Asset, Organization, SuperAdminPolicy, User};

#[laravel::input]
#[validate(authorize(SuperAdminPolicy::administer))]
pub struct OrganizationForm {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SuperAdminPolicy::administer, ()).await?;

    let organizations = Organization::query()
        .filter(Organization::is_active())
        .order_by(Organization::is_default.desc())
        .order_by(Organization::name)
        .get()
        .await?;
    let mut rows = Vec::with_capacity(organizations.len());
    for organization in organizations {
        let members = organization.members().await?.len();
        let assets = Asset::query()
            .filter(Asset::organization_id.eq(organization.id))
            .count()
            .await?;
        rows.push(json!({
            "id": organization.id,
            "name": organization.name,
            "is_default": organization.is_default,
            "members_count": members,
            "assets_count": assets,
            "created_at": organization.created_at,
        }));
    }

    Ok(inertia::render(
        "Settings/Organizations",
        props! { organizations => rows },
    ))
}

pub async fn store(Valid(form): Valid<OrganizationForm>) -> laravel::Result<Redirect> {
    let organization = create!(Organization {
        name: form.name.trim(),
        signing_secret: Organization::generate_signing_secret(),
    })
    .await?;
    actions::organizations::provide_storage(&organization).await?;
    inertia::flash(
        "toast",
        format!("{} created. Invite its members from Members.", organization.name),
    )?;

    Ok(redirect!(index))
}

pub async fn update(mut organization: Organization, Valid(form): Valid<OrganizationForm>) -> laravel::Result<Redirect> {
    laravel::abort_if(organization.deleted_at.is_some(), 404)?;

    update!(organization { name: form.name.trim() }).await?;
    inertia::flash("toast", "Organization renamed.")?;

    Ok(redirect!(index))
}

/// Hides the organization right away, then deletes it with everything in it in the background.
pub async fn destroy(user: Authenticated<User>, mut organization: Organization) -> laravel::Result<Redirect> {
    user.authorize(SuperAdminPolicy::administer, ()).await?;
    laravel::abort_if(organization.deleted_at.is_some(), 404)?;
    if organization.is_default {
        invalid!(organization => "The default organization can't be deleted.");
    }

    update!(organization {
        deleted_at: laravel::now()
    })
    .await?;
    PurgeOrganization {
        organization_id: organization.id,
    }
    .dispatch()
    .await?;
    inertia::flash(
        "toast",
        format!("{} is being deleted, with all its assets.", organization.name),
    )?;

    Ok(redirect!(index))
}
