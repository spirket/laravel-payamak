use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("payamak_messages", |table| {
            table.boolean("voice").default(false);
        })
        .await
}
