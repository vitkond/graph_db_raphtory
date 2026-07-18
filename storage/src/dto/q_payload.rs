use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RPayload {
    pub timestamp: String,
    pub id: String,
    pub r#type: String,
    pub user_id: String,
    pub payload: String,
    pub key: String,
    pub event_type: String,
}
