use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("work_days", |table| {
            table.integer("started_at_minute").nullable();
            table.integer("ended_at_minute").nullable();
        })
        .await
}
