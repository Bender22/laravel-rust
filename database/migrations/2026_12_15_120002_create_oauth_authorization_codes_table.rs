use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("oauth_authorization_codes", |table| {
            table.ulid("id").primary();
            table.string("code_hash").index();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("client_id");
            table.text("redirect_uri");
            table.string("code_challenge");
            table.string("scope");
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
