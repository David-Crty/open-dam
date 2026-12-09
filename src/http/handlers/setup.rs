use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::library;
use crate::models::{Driver, Role, StorageLocation, StorageSettings, User};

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
}

pub async fn create() -> laravel::Result<Page> {
    abort_if_installed().await?;

    Ok(inertia::render("Setup/Create", ()))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Installation>) -> laravel::Result<Redirect> {
    abort_if_installed().await?;

    let admin = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role: Role::Admin,
        email_verified_at: laravel::now(),
    })
    .await?;

    if StorageLocation::default_location().await?.is_none() {
        create!(StorageLocation {
            name: "Local storage",
            driver: Driver::Local,
            settings: (StorageSettings {
                root: Some("storage/app/assets".to_owned()),
                ..StorageSettings::default()
            }),
            is_default: true,
        })
        .await?;
    }

    auth.login(&admin).await?;
    inertia::flash("toast", "Welcome to Open DAM! Upload your first assets to get started.")?;

    Ok(redirect!(library::index))
}

async fn abort_if_installed() -> laravel::Result<()> {
    laravel::abort_if(User::query().exists().await?, 404)
}
