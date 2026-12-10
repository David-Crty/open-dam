use laravel::config::Section;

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
