use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table.boolean("can_manage_accounts").default(false);
            table.boolean("can_manage_settings").default(false);
        })
        .await?;

    tx.query("UPDATE roles SET can_manage_accounts = TRUE, can_manage_settings = TRUE WHERE slug = 'admin'")
        .statement()
        .await?;

    Ok(())
}
