use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::library;
use crate::models::{Organization, User};

#[laravel::input]
#[validate(anyone)]
pub struct Installation {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[serde(default)]
    sample_library: bool,
}

pub async fn create() -> laravel::Result<Page> {
    abort_if_installed().await?;

    Ok(inertia::render("Setup/Create", ()))
}

/// Creates the first account, a super admin who administers the default organization.
pub async fn store(auth: Auth<User>, Valid(form): Valid<Installation>) -> laravel::Result<Redirect> {
    abort_if_installed().await?;

    let admin = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        is_super_admin: true,
        email_verified_at: laravel::now(),
    })
    .await?;

    let organization = Organization::first_where(Organization::is_default.eq(true))
        .await?
        .or_abort(500)?;
    admin.join(organization.id, "admin").await?;
    actions::organizations::provide_storage(&organization).await?;
    if form.sample_library {
        actions::sample_library::install(organization.id, &admin).await?;
    }

    auth.login(&admin).await?;
    let welcome = if form.sample_library {
        "Welcome to Open DAM! Explore the sample library, or upload your own assets."
    } else {
        "Welcome to Open DAM! Upload your first assets to get started."
    };
    inertia::flash("toast", welcome)?;

    Ok(redirect!(library::index))
}

async fn abort_if_installed() -> laravel::Result<()> {
    laravel::abort_if(User::query().exists().await?, 404)
}
