use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Asset;

/// A transformed rendition of an asset, generated once and kept on the asset's storage.
#[model]
pub struct Derivative {
    pub id: u64,
    pub asset_id: u64,
    pub key: String,
    pub transformation: String,
    pub format: String,
    pub path: String,
    pub size: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub asset: BelongsTo<Asset>,
}
