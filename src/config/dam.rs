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
    /// Whether `/media/fetch` serves Dynamic Image Transformation URLs, which fetch images from
    /// any S3 bucket the server can read, a public URL, or the local source directory.
    #[env("DAM_DYNAMIC_IMAGES", default = false)]
    pub dynamic_images: bool,
    /// The folder of an organization's default storage location that dynamic images are saved in.
    #[env("DAM_DYNAMIC_IMAGES_PATH", default = "dynamic")]
    pub dynamic_images_path: String,
    /// Dynamic images nobody requested for this many days are deleted, and rendered again when asked.
    #[env("DAM_DYNAMIC_IMAGES_TTL_DAYS", default = 30)]
    pub dynamic_images_ttl_days: u32,
    /// The server directory that local sources are read from; nothing outside it can be fetched.
    #[env("DAM_DYNAMIC_LOCAL_ROOT", default = "storage/app/sources")]
    pub dynamic_local_root: String,
    /// Lets URL sources reach localhost and private networks. For development only: in production it
    /// lets anyone who can build a URL make the server request its own internal services.
    #[env("DAM_DYNAMIC_ALLOW_PRIVATE_URLS", default = false)]
    pub dynamic_allow_private_urls: bool,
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

/// The processes `open-dam start` runs, so one image can serve, work, or both.
#[derive(Clone, Debug, Section)]
pub struct Processes {
    #[env("ENABLE_WEB_SERVER", default = true)]
    pub web_server: bool,
    #[env("ENABLE_QUEUE_WORKER", default = true)]
    pub queue_worker: bool,
    #[env("ENABLE_SCHEDULER", default = true)]
    pub scheduler: bool,
    #[env("ENABLE_DATABASE_MIGRATION", default = true)]
    pub database_migration: bool,
}

impl Processes {
    /// The arguments of each long-running command to start.
    pub fn commands(&self) -> Vec<&'static [&'static str]> {
        [
            (self.web_server, &[][..]),
            (self.queue_worker, &["queue:work"][..]),
            (self.scheduler, &["schedule:work"][..]),
        ]
        .into_iter()
        .filter_map(|(enabled, args)| enabled.then_some(args))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Processes;

    fn processes(web_server: bool, queue_worker: bool, scheduler: bool) -> Processes {
        Processes {
            web_server,
            queue_worker,
            scheduler,
            database_migration: true,
        }
    }

    #[test]
    fn it_runs_every_enabled_process() {
        assert_eq!(
            processes(true, true, true).commands(),
            [&[][..], &["queue:work"], &["schedule:work"]]
        );
    }

    #[test]
    fn it_runs_only_what_is_enabled() {
        assert_eq!(processes(false, true, false).commands(), [&["queue:work"][..]]);
        assert!(processes(false, false, false).commands().is_empty());
    }
}
