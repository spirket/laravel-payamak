use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payamak_messages", |table| {
            table.id();
            table.string("to");
            table.text("text").nullable();
            table.string("template").nullable();
            table.text("vars").nullable();
            table.string("status");
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.text("error").nullable();
            table.timestamp("created_at").index();
        })
        .await
}
