use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table.boolean("can_money").default(false);
        })
        .await?;

    tx.query("UPDATE roles SET can_money = TRUE WHERE slug = 'user'")
        .statement()
        .await?;

    Ok(())
}
