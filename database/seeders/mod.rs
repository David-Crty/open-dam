mod large_library;

use laravel::db::seeder;
use laravel::model::{create, update};

use crate::actions;
use crate::config::compose::ComposeS3;
pub use large_library::large_library;

use crate::models::{Driver, InstanceSettings, Organization, S3Credentials, StorageLocation, StorageSettings, User};

/// Development data: known logins, dynamic images open to local URLs, the compose S3 bucket as the
/// default storage, and the sample library in it.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let mut organization = Organization::find_or_fail(Organization::DEFAULT_ID).await?;

    InstanceSettings {
        dynamic_images: true,
        dynamic_allow_private_urls: true,
        ..InstanceSettings::default()
    }
    .save()
    .await?;
    let mut settings = organization.settings.clone();
    settings.dynamic_images = true;
    update!(organization { settings }).await?;

    let admin = create!(User::factory().super_admin().admin() {
        name: "Admin",
        email: "admin@example.com",
    })
    .await?;
    create!(User::factory().editor() {
        name: "Editor",
        email: "editor@example.com",
    })
    .await?;

    actions::organizations::provide_storage(&organization).await?;
    let s3 = laravel::config().section::<ComposeS3>().clone();
    let mut bucket = create!(StorageLocation {
        organization_id: organization.id,
        name: "Compose S3",
        driver: Driver::S3,
        settings: (StorageSettings {
            bucket: Some(s3.bucket.clone()),
            endpoint: Some(format!("http://127.0.0.1:{}", s3.port)),
            path_style: true,
            ..StorageSettings::default()
        }),
    })
    .await?;
    bucket
        .update()
        .credentials(S3Credentials {
            access_key_id: s3.access_key.clone(),
            secret_access_key: s3.secret_key.clone(),
        })
        .await?;
    bucket.make_default().await?;

    actions::sample_library::install(organization.id, &admin).await?;

    Ok(())
}
