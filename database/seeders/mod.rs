use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Driver, Folder, Preset, Role, StorageLocation, StorageSettings, User, Visibility};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Admin",
        email: "admin@example.com",
        role: Role::Admin,
    })
    .await?;
    create!(User::factory() {
        name: "Editor",
        email: "editor@example.com",
        role: Role::Editor,
    })
    .await?;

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

    let marketing = create!(Folder {
        name: "Marketing",
        visibility: Visibility::Public
    })
    .await?;
    create!(Folder {
        parent_id: marketing.id,
        name: "Campaigns",
        visibility: Visibility::Public
    })
    .await?;
    create!(Folder {
        name: "Internal",
        visibility: Visibility::Private
    })
    .await?;

    create!([
        Preset {
            name: "thumbnail",
            transformation: "c_fill,w_300,h_300",
            description: "Square thumbnail"
        },
        Preset {
            name: "hero",
            transformation: "c_fill,g_center,w_1600,h_600,q_80",
            description: "Wide page header"
        },
        Preset {
            name: "social",
            transformation: "c_fill,w_1200,h_630",
            description: "Open Graph image"
        },
    ])
    .await?;

    Ok(())
}
