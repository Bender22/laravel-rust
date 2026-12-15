use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title");
            table.text("description").nullable();
            table.boolean("completed").default(false);
            table.timestamps();
        })
        .await
}
