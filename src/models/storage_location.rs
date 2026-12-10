use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use laravel::config::filesystems::{LocalDisk, S3Disk};
use laravel::crypt::Encrypted;
use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::storage::{self, Disk};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Organization, Owned};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Driver {
    Local,
    S3,
}

/// Where a location keeps its files. Local locations use `root`; S3 locations use the rest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]
pub struct StorageSettings {
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub bucket: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub path_style: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct S3Credentials {
    pub access_key_id: String,
    pub secret_access_key: String,
}

#[model]
pub struct StorageLocation {
    pub id: u64,
    pub organization_id: u64,
    pub name: String,
    pub driver: Driver,
    pub settings: StorageSettings,
    #[serde(skip)]
    pub credentials: Option<Encrypted<S3Credentials>>,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A location's disk, with the version of the settings it was built from.
struct CachedDisk {
    version: i64,
    settings: StorageSettings,
    disk: Disk,
}

static DISKS: LazyLock<Mutex<HashMap<u64, CachedDisk>>> = LazyLock::new(Default::default);

impl StorageLocation {
    /// Where an organization's new uploads go.
    pub async fn default_for(organization_id: u64) -> laravel::Result<Option<StorageLocation>> {
        StorageLocation::query()
            .filter(StorageLocation::organization_id.eq(organization_id) & StorageLocation::is_default.eq(true))
            .first()
            .await
    }

    /// The disk this location reads and writes, built once per version of its settings.
    pub fn disk(&self) -> laravel::Result<Disk> {
        let version = self.updated_at.as_millisecond();
        let mut disks = DISKS.lock().unwrap_or_else(PoisonError::into_inner);

        if let Some(cached) = disks.get(&self.id)
            && cached.version == version
            && cached.settings == self.settings
        {
            return Ok(cached.disk.clone());
        }

        let disk = self.build_disk()?;
        disks.insert(
            self.id,
            CachedDisk {
                version,
                settings: self.settings.clone(),
                disk: disk.clone(),
            },
        );

        Ok(disk)
    }

    fn build_disk(&self) -> laravel::Result<Disk> {
        match self.driver {
            Driver::Local => {
                let root = self.settings.root.as_deref().unwrap_or("storage/app/assets");
                storage::build(LocalDisk::new(root))
            }
            Driver::S3 => {
                let mut disk = S3Disk::new(
                    self.settings.bucket.clone().unwrap_or_default(),
                    self.settings.region.clone().unwrap_or_else(|| "us-east-1".to_owned()),
                );
                if let Some(credentials) = &self.credentials {
                    disk = disk.credentials(credentials.access_key_id.clone(), credentials.secret_access_key.clone());
                }
                if let Some(endpoint) = self.settings.endpoint.as_deref().filter(|e| !e.is_empty()) {
                    disk = disk.endpoint(endpoint);
                }
                if self.settings.path_style {
                    disk = disk.path_style();
                }
                storage::build(disk)
            }
        }
    }

    /// Makes this location the one the organization's new uploads go to.
    pub async fn make_default(&mut self) -> laravel::Result<()> {
        let others = StorageLocation::query()
            .filter(StorageLocation::organization_id.eq(self.organization_id) & StorageLocation::id.ne(self.id));
        laravel::model::update!(others { is_default: false }).await?;
        laravel::model::update!(self { is_default: true }).await?;

        Ok(())
    }
}

impl Owned for StorageLocation {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(StorageLocation)]
pub struct StorageLocationFactory;

impl StorageLocationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StorageLocation> {
        let root = std::env::temp_dir()
            .join("open-dam-tests")
            .join(laravel::str::random(16))
            .to_string_lossy()
            .into_owned();

        create!(StorageLocation {
            organization_id: Organization::DEFAULT_ID,
            name: "Local storage",
            driver: Driver::Local,
            settings: (StorageSettings {
                root: Some(root),
                ..StorageSettings::default()
            }),
            is_default: true,
        })
    }
}
