use super::rooms::is_member;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode};
use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
    routing::get,
};
use sqlx::PgPool;
use sqlx::types::Uuid;
use tokio::sync::broadcast;

use super::super::auth::token_handle;
use super::super::structs::appstate::AppState;
use super::messages::save_msgs;

pub fn socket_router() -> Router<AppState> {
    Router::new().route("/", get(ws_handler))
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(room_id): Path<Uuid>,
) -> Result<Response, StatusCode> {
    let token = headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::NOT_FOUND)?;

    if !token_handle::valdiate_token(token.to_string()) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let username: String = token_handle::get_username_from_token(token.to_string());
    let u_id: Uuid = token_handle::get_uuid_from_token(token.to_string()).unwrap();

    let member = is_member(&room_id, &u_id, &state.db).await.map_err(|err| {
        eprintln!("Room membership lookup failed: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    if !member {
        return Err(StatusCode::FORBIDDEN);
    }

    let tx = {
        let mut rooms = state.rooms.write().await;

        rooms
            .entry(room_id)
            .or_insert_with(|| broadcast::channel::<String>(100).0)
            .clone()
    };

    let rx = tx.subscribe();

    //also send the latest 50 or so msgs to the client
    //

    Ok(ws.on_upgrade(move |socket| async move {
        handle_socket(socket, tx, rx, username, u_id, room_id, &state.db).await;
    }))
}

async fn handle_socket(
    mut socket: WebSocket,
    tx: broadcast::Sender<String>,
    mut rx: broadcast::Receiver<String>,
    username: String,
    u_id: Uuid,
    room_id: Uuid,
    db: &PgPool,
) {
    loop {
        tokio::select! {
            //get from client to server
            incoming = socket.recv() => {
                // Handle message from this client
                match incoming {
                    Some(Ok(Message::Text(msg))) => {

                        save_msgs(&u_id , &room_id, &msg.as_str() , db).await;

                        let _ = tx.send(format!("{}: {}", username, msg));

                    }
                    None | Some(Ok(Message::Close(_))) | Some(Err(_)) => break,
                    _ => {}
                }
            }

            //from server to the client
            outgoing = rx.recv() => {
                // Send broadcast message to this client
                match outgoing {
                    Ok(text) => {
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                }
            }


        }
    }
}
