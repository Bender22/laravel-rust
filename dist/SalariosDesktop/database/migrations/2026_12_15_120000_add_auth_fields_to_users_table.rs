use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("username").nullable().unique();
            table.boolean("is_admin").default(false);
            table.boolean("must_change_password").default(false);
            table.integer("token_version").default(0);
        })
        .await?;

    tx.query("UPDATE users SET username = email WHERE username IS NULL")
        .statement()
        .await?;

    Ok(())
}
