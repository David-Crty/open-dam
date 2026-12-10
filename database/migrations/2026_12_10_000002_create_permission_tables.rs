use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await?;

    tx.query(
        "INSERT INTO permissions (name, guard_name, created_at, updated_at)
         SELECT name, 'web', now(), now()
         FROM unnest(ARRAY['view-assets', 'upload-assets', 'edit-assets', 'delete-assets', 'manage-folders',
                           'manage-presets', 'share-assets', 'manage-storage', 'manage-members',
                           'manage-settings']) AS name",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO roles (name, guard_name, team_id, created_at, updated_at)
         SELECT name, 'web', NULL, now(), now() FROM unnest(ARRAY['admin', 'editor', 'viewer']) AS name",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO role_has_permissions (permission_id, role_id)
         SELECT permissions.id, roles.id FROM permissions, roles
         WHERE roles.name = 'admin'
            OR (roles.name = 'editor' AND permissions.name NOT IN ('manage-storage', 'manage-members', 'manage-settings'))
            OR (roles.name = 'viewer' AND permissions.name = 'view-assets')",
    )
    .statement()
    .await?;

    Ok(())
}
