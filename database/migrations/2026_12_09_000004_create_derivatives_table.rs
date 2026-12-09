use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("derivatives", |table| {
            table.id();
            table.foreign_id("asset_id").constrained().cascade_on_delete();
            table.string("key").length(64);
            table.string("transformation").length(1000);
            table.string("format").length(10);
            table.string("path").length(500);
            table.big_integer("size");
            table.timestamps();

            table.unique(["asset_id", "key"]);
        })
        .await
}
