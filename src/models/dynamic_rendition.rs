use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::StorageLocation;

/// A Dynamic Image Transformation output, saved in the organization's default storage location.
#[model]
pub struct DynamicRendition {
    pub id: u64,
    pub organization_id: u64,
    pub storage_location_id: u64,
    /// Identifies the source, transformation, and output format together.
    pub key: String,
    /// The fetch request it was rendered from, as JSON.
    pub source: String,
    pub transformation: String,
    pub format: String,
    pub path: String,
    pub size: u64,
    pub last_used_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub storage_location: BelongsTo<StorageLocation>,
}
