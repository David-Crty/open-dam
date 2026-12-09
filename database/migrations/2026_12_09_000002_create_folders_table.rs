use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("folders", |table| {
            table.id();
            table.foreign_id("parent_id").nullable().references("folders").cascade_on_delete();
            table.string("name");
            table.string("visibility").length(20);
            table.timestamps();

            table.unique(["parent_id", "name"]);
        })
        .await
}
