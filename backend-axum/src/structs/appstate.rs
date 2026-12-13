use sqlx::{PgPool, types::Uuid};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{RwLock, broadcast};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    //maps rooms uuid to a socket.
    pub rooms: Arc<RwLock<HashMap<Uuid, broadcast::Sender<String>>>>,
}
