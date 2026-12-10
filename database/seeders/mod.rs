use laravel::db::seeder;
use laravel::model::{create, update};

use crate::actions;
use crate::models::{Folder, InstanceSettings, Organization, Preset, User, Visibility};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let mut organization = Organization::find_or_fail(Organization::DEFAULT_ID).await?;
    let organization_id = organization.id;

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

    create!(User::factory().super_admin().admin() {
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

    let marketing = create!(Folder {
        organization_id,
        name: "Marketing",
        visibility: Visibility::Public
    })
    .await?;
    create!(Folder {
        organization_id,
        parent_id: marketing.id,
        name: "Campaigns",
        visibility: Visibility::Public
    })
    .await?;
    create!(Folder {
        organization_id,
        name: "Internal",
        visibility: Visibility::Private
    })
    .await?;

    create!([
        Preset {
            organization_id,
            name: "thumbnail",
            transformation: "c_fill,w_300,h_300,f_auto",
            description: "Square library thumbnail"
        },
        Preset {
            organization_id,
            name: "hero",
            transformation: "c_fill,w_1600,h_900,f_auto",
            description: "Homepage hero"
        },
        Preset {
            organization_id,
            name: "og-image",
            transformation: "c_fill,w_1200,h_630,f_jpg",
            description: "Social card"
        },
    ])
    .await?;

    Ok(())
}
