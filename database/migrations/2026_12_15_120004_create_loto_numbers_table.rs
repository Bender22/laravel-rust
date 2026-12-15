use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("loto_numbers", |table| {
            table.id();
            table.integer("position").unique();
            table.integer("number");
            table.timestamps();
        })
        .await
}
