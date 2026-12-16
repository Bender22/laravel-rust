use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("work_days", |table| {
            table.drop_unique(["user_id", "work_date"]);
            table.index(["user_id", "work_date"]);
        })
        .await
}
