use laravel::crypt;
use laravel::db::{self, Transaction};

use crate::models::Organization;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.boolean("is_default").default(false);
            table.jsonb("settings").default("{}");
            table.text("signing_secret");
            table.soft_deletes();
            table.timestamps();
        })
        .await?;

    let signing_secret = crypt::encrypt_string(&Organization::generate_signing_secret())?;
    db::query!(
        tx,
        "INSERT INTO organizations (name, is_default, signing_secret, created_at, updated_at)
         VALUES ('Default', true, {signing_secret}, now(), now())"
    )
    .insert()
    .await?;

    Ok(())
}
