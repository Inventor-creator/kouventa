use super::super::structs::appstate::AppState;
use axum::{Router, routing::get};

pub fn build_router_root() -> Router<AppState> {
    return Router::new().route("/", get(get_root));
}

pub async fn get_root() -> String {
    "hi".to_string()
}
