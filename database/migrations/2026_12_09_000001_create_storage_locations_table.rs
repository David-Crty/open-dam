use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("storage_locations", |table| {
            table.id();
            table.string("name");
            table.string("driver").length(20);
            table.jsonb("settings");
            table.text("credentials").nullable();
            table.boolean("is_default").default(false);
            table.timestamps();
        })
        .await
}
