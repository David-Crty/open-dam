use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO permissions (name, guard_name, created_at, updated_at)
         VALUES ('fetch-images', 'web', now(), now())",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO role_has_permissions (permission_id, role_id)
         SELECT permissions.id, roles.id FROM permissions, roles
         WHERE permissions.name = 'fetch-images' AND roles.name IN ('admin', 'editor') AND roles.team_id IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("dynamic_renditions", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table
                .foreign_id("storage_location_id")
                .constrained()
                .cascade_on_delete();
            table.string("key").length(64);
            table.text("source");
            table.text("transformation");
            table.string("format").length(10);
            table.string("path");
            table.big_integer("size");
            table.timestamp("last_used_at");
            table.timestamps();
            table.unique(["organization_id", "key"]);
            table.index(["last_used_at"]);
        })
        .await
}
