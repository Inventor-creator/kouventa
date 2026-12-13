use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub id: Uuid,
    pub sub: String, // User ID
    pub exp: u64,    // Expiry timestamp
    pub iss: String, // Issuer
}
