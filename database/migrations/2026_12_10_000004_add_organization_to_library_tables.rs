use laravel::db::{AssertSqlSafe, Transaction};

const TABLES: [&str; 7] = [
    "storage_locations",
    "folders",
    "assets",
    "presets",
    "share_links",
    "invitations",
    "api_keys",
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in TABLES {
        tx.schema()
            .alter(table, |blueprint| {
                blueprint
                    .foreign_id("organization_id")
                    .nullable()
                    .constrained()
                    .cascade_on_delete();
            })
            .await?;
        tx.query(AssertSqlSafe(format!(
            "UPDATE {table} SET organization_id = (SELECT id FROM organizations WHERE is_default)"
        )))
        .statement()
        .await?;
        tx.query(AssertSqlSafe(format!(
            "ALTER TABLE {table} ALTER COLUMN organization_id SET NOT NULL"
        )))
            .statement()
            .await?;
    }

    tx.schema()
        .alter("presets", |table| {
            table.drop_unique(["name"]);
            table.unique(["organization_id", "name"]);
        })
        .await
}
