use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct Msg {
    pub id: Uuid,
    pub chatroom_id: Uuid,
    pub user_id: Uuid,
    pub content: String,
    pub username: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MsgPageCall {
    pub which_page: i64,
    pub chatroom_id: Uuid,
    pub user_id: Uuid,
    pub cursor: Option<Uuid>,
}
