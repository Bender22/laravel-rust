use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET username = LOWER(username) WHERE username IS NOT NULL")
        .statement()
        .await?;

    Ok(())
}
