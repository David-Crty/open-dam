use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("presets", |table| {
            table.id();
            table.string("name").length(64).unique();
            table.string("transformation").length(1000);
            table.text("description").nullable();
            table.timestamps();
        })
        .await
}
