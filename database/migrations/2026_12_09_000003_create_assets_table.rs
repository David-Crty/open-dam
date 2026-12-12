use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assets", |table| {
            table.id();
            table.string("public_id").unique();
            table.foreign_id("folder_id").nullable().references("folders").null_on_delete();
            table.foreign_id("storage_location_id").constrained().restrict_on_delete();
            table.foreign_id("uploaded_by").nullable().references("users").null_on_delete();
            table.string("path").length(500);
            table.string("filename");
            table.string("title");
            table.text("alt_text").nullable();
            table.text("description").nullable();
            table.jsonb("tags").default("[]");
            table.string("kind").length(20);
            table.string("mime_type");
            table.string("extension").length(20);
            table.big_integer("size");
            table.string("checksum").length(64).index();
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.string("dominant_color").length(7).nullable();
            table.jsonb("metadata").default("{}");
            table.timestamp("analyzed_at").nullable();
            table.soft_deletes();
            table.text("deleted_folder_path").nullable();
            table.timestamps();

            table.index(["folder_id", "created_at"]);
            table.index(["uploaded_by"]);
            table.index(["deleted_at"]);
        })
        .await
}
