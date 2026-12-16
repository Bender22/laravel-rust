use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("oauth_refresh_tokens", |table| {
            table.ulid("id").primary();
            table.string("token_hash").unique();
            table.string("family_id").index();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("client_id");
            table.string("scope");
            table.integer("token_version");
            table.timestamp("expires_at").index();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await
}
