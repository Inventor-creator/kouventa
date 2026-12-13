use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct Rooms {
    pub id: Uuid,
    pub name: String,
}
impl Rooms {
    pub fn new(id: Uuid, name: String) -> Self {
        Self { id, name }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GetRooms {
    pub user_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UserRoom {
    pub user_id: Uuid,
    pub chatroom_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ConnectRoom {
    pub room_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct InvRoom {
    pub room_id: Uuid,
    pub username: String,
}
