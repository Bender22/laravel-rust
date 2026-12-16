use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET name = UPPER(SUBSTR(name, 1, 1)) || SUBSTR(name, 2) WHERE name IS NOT NULL AND name <> ''")
        .statement()
        .await?;

    Ok(())
}
