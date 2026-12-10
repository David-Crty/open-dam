use laravel::queue::{Queueable, job};

use crate::actions;

/// Deletes an organization that was marked deleted, files and all.
#[derive(Queueable)]
pub struct PurgeOrganization {
    pub organization_id: u64,
}

#[job]
impl PurgeOrganization {
    pub async fn handle(self) -> laravel::Result<()> {
        actions::organizations::purge(self.organization_id).await
    }
}
