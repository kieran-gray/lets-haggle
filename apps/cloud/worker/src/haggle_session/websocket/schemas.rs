use lets_haggle_workers_shared::User;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAttachment {
    pub user: User,
    pub session_id: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionRealtimeMessage<T> {
    Snapshot { data: T },
    Pong,
}
