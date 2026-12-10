use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.boolean("is_default").default(false);
            table.jsonb("settings").default("{}");
            table.soft_deletes();
            table.timestamps();
        })
        .await?;

    tx.query("INSERT INTO organizations (name, is_default, created_at, updated_at) VALUES ('Default', true, now(), now())")
        .statement()
        .await?;

    Ok(())
}
