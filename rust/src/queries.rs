use laravel::db::{self, FromRow};
use laravel::time::Timestamp;

use crate::actions::TABLE;

/// A stored message.
#[derive(FromRow)]
pub(crate) struct StoredMessage {
    pub id: i64,
    pub to: String,
    pub text: Option<String>,
    pub template: Option<String>,
    pub vars: Option<String>,
    pub voice: bool,
    pub status: String,
    pub provider: Option<String>,
    pub provider_id: Option<String>,
    pub error: Option<String>,
    pub created_at: Timestamp,
}

/// Reads the newest stored messages.
pub(crate) async fn latest_messages(limit: u64) -> laravel::Result<Vec<StoredMessage>> {
    db::table(TABLE).latest("id").limit(limit).get().await
}
