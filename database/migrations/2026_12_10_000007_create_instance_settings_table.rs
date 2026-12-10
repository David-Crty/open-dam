use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("instance_settings", |table| {
            table.id();
            table.jsonb("settings").default("{}");
            table.timestamps();
        })
        .await?;

    tx.query("INSERT INTO instance_settings (settings, created_at, updated_at) VALUES ('{}', now(), now())")
        .statement()
        .await?;

    Ok(())
}
