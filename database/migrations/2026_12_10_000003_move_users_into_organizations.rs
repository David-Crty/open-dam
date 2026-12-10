use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_super_admin").default(false);
        })
        .await?;

    tx.query("UPDATE users SET is_super_admin = true WHERE role = 'admin'")
        .statement()
        .await?;
    tx.query(
        "INSERT INTO model_has_roles (role_id, model_type, model_id, team_id)
         SELECT roles.id, 'user', users.id, organizations.id
         FROM users
         JOIN roles ON roles.name = users.role AND roles.team_id IS NULL
         JOIN organizations ON organizations.is_default",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("users", |table| {
            table.drop_column("role");
        })
        .await
}
