use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invitations", |table| {
            table.string("role").length(64).change();
        })
        .await?;

    tx.schema()
        .alter("api_keys", |table| {
            table.jsonb("scopes").nullable();
        })
        .await
}
