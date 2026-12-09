mod start;
mod users;

use laravel::console::{Console, command};
use laravel::schedule::{self, Schedule};

use crate::actions;

/// Permanently delete assets that have been in the trash longer than the retention period.
#[command("dam:purge-trash")]
async fn purge_trash(console: &mut Console) -> laravel::Result<()> {
    let purged = actions::assets::purge_expired_trash().await?;
    console.line(format!("Purged {purged} trashed assets."));

    Ok(())
}

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("dam:purge-trash").daily();
}
