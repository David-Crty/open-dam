use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::time::Duration;

use laravel::console::{Console, command};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use tokio::process::Command;
use tokio::task::JoinSet;

use crate::config::processes::Processes;

const MIGRATION_ATTEMPTS: u32 = 30;

/// Run what the ENABLE_* variables turn on: migrations, then the web server, queue worker, and scheduler.
#[command("start")]
async fn start(console: &mut Console) -> laravel::Result<u8> {
    let processes = laravel::config().section::<Processes>().clone();
    let executable = std::env::current_exe()?;
    let app_key = app_key(&executable).await?;

    if processes.database_migration && !migrate(&executable, &app_key, console).await? {
        console.error("The database is still unreachable; giving up.");
        return Ok(1);
    }

    let commands = processes.commands();
    match commands.as_slice() {
        [] => {
            console.error("Nothing to run: set ENABLE_WEB_SERVER, ENABLE_QUEUE_WORKER, or ENABLE_SCHEDULER to true.");
            Ok(1)
        }
        [only] => Err(std::process::Command::new(&executable)
            .args(*only)
            .env("APP_KEY", &app_key)
            .exec()
            .into()),
        _ => supervise(&executable, &app_key, &commands, console).await,
    }
}

/// The application key from the environment, or else one kept in the storage volume, generated once.
async fn app_key(executable: &Path) -> laravel::Result<String> {
    if let Some(key) = laravel::config().app.key.clone().filter(|key| !key.is_empty()) {
        return Ok(key);
    }

    let path = laravel::config().app.storage_path("app/.app-key");
    if let Ok(key) = std::fs::read_to_string(&path) {
        return Ok(key.trim().to_owned());
    }

    let output = Command::new(executable)
        .args(["key:generate", "--show", "--no-interaction"])
        .output()
        .await?;
    let printed = String::from_utf8_lossy(&output.stdout);
    let key = printed
        .split_whitespace()
        .find(|word| word.starts_with("base64:"))
        .ok_or_else(|| laravel::Error::msg("key:generate printed no key"))?
        .to_owned();

    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?
        .write_all(key.as_bytes())?;
    eprintln!("Generated an application key in {}.", path.display());

    Ok(key)
}

/// Runs migrations, retrying while the database starts up, as it may under Docker Compose.
async fn migrate(executable: &Path, app_key: &str, console: &mut Console) -> laravel::Result<bool> {
    for attempt in 1..=MIGRATION_ATTEMPTS {
        let status = Command::new(executable)
            .args(["migrate", "--force", "--no-interaction"])
            .env("APP_KEY", app_key)
            .status()
            .await?;
        if status.success() {
            return Ok(true);
        }
        if attempt < MIGRATION_ATTEMPTS {
            console.warn("Waiting for the database...");
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }

    Ok(false)
}

/// Runs the commands side by side. When one stops, or the container is asked to stop, all stop.
async fn supervise(
    executable: &Path,
    app_key: &str,
    commands: &[&[&str]],
    console: &mut Console,
) -> laravel::Result<u8> {
    let shutdown = console.trap_shutdown()?;
    let mut children = JoinSet::new();
    let mut pids = Vec::new();

    for args in commands {
        let mut child = Command::new(executable).args(*args).env("APP_KEY", app_key).spawn()?;
        pids.extend(child.id());
        children.spawn(async move { child.wait().await });
    }

    let status = tokio::select! {
        finished = children.join_next() => match finished {
            Some(Ok(Ok(status))) => status.code().unwrap_or(1),
            _ => 1,
        },
        () = shutdown.wait() => 0,
    };

    for pid in pids {
        let _ = kill(Pid::from_raw(pid as i32), Signal::SIGTERM);
    }
    while children.join_next().await.is_some() {}

    Ok(u8::try_from(status).unwrap_or(1))
}
