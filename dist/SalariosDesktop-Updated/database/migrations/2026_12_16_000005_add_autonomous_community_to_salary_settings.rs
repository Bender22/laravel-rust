use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("salary_settings", |table| {
            table.string("autonomous_community").default("");
        })
        .await
}
