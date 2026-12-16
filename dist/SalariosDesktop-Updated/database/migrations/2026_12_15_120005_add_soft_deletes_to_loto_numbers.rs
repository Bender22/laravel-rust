use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("loto_numbers", |table| {
            table.drop_unique(["position"]);
            table.timestamp("deleted_at").nullable();
        })
        .await
}
