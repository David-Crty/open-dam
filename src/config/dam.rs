use laravel::config::Section;

use crate::models::Visibility;

/// Settings for how Open DAM stores and delivers assets.
#[derive(Clone, Debug, Section)]
pub struct Dam {
    /// The visibility new top-level folders and root assets get.
    #[env("DAM_DEFAULT_VISIBILITY", default = "public")]
    pub default_visibility: String,
    /// Whether ad-hoc transformation URLs must carry a signature. Named presets never need one.
    #[env("DAM_SIGNED_TRANSFORMATIONS", default = false)]
    pub signed_transformations: bool,
    /// The largest file an upload may send, in megabytes.
    #[env("DAM_MAX_UPLOAD_MB", default = 100)]
    pub max_upload_mb: u64,
    /// The largest width or height, in pixels, a transformation may produce.
    #[env("DAM_MAX_DIMENSION", default = 5000)]
    pub max_dimension: u32,
    /// How many days trashed assets are kept before they are purged.
    #[env("DAM_TRASH_RETENTION_DAYS", default = 30)]
    pub trash_retention_days: u32,
}

impl Dam {
    pub fn current() -> Self {
        laravel::config().section::<Dam>().clone()
    }

    pub fn default_visibility(&self) -> Visibility {
        match self.default_visibility.trim().to_lowercase().as_str() {
            "private" => Visibility::Private,
            _ => Visibility::Public,
        }
    }
}
