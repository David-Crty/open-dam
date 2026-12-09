use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("share_links", |table| {
            table.id();
            table.string("token").length(64).unique();
            table.string("name");
            table.foreign_id("asset_id").nullable().references("assets").cascade_on_delete();
            table.foreign_id("folder_id").nullable().references("folders").cascade_on_delete();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.string("password").nullable();
            table.boolean("allow_download").default(true);
            table.timestamp("expires_at").nullable();
            table.integer("view_count").default(0);
            table.timestamp("last_viewed_at").nullable();
            table.timestamps();
        })
        .await
}
