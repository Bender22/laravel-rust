use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DELETE FROM roles WHERE slug = 'loto_viewer' AND NOT EXISTS (SELECT 1 FROM users WHERE users.role = roles.slug)",
    )
    .statement()
    .await?;

    Ok(())
}
