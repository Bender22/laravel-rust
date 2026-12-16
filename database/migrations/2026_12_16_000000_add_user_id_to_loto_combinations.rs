use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("loto_combinations", |table| {
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.index("user_id");
        })
        .await?;

    tx.query(
        "UPDATE loto_combinations SET user_id = (SELECT id FROM users ORDER BY id ASC LIMIT 1) WHERE user_id IS NULL AND EXISTS (SELECT 1 FROM users)",
    )
    .statement()
    .await?;

    Ok(())
}
