use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table.boolean("can_salary").default(false);
        })
        .await?;

    db::query!("UPDATE roles SET can_salary = TRUE WHERE slug = 'user'")
        .update()
        .await?;

    Ok(())
}
