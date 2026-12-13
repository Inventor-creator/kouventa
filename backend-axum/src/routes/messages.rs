use crate::structs::claims::Claims;
use crate::structs::messages::{Msg, MsgPageCall};

use axum::extract::{Json, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Extension, Router};
use sqlx::PgPool;
use sqlx::types::Uuid;

use crate::structs::appstate::AppState;

pub fn build_msg_router() -> Router<AppState> {
    Router::new().route("/get_msgs_page", get(get_msgs_pages))
}

pub async fn save_msgs(u_id: &Uuid, r_id: &Uuid, content: &str, db: &PgPool) {
    let _result = sqlx::query!(
        "INSERT INTO messages(user_id , chatroom_id, content) VALUES($1 ,$2, $3)",
        u_id,
        r_id,
        content
    )
    .execute(db)
    .await;
}

async fn get_msgs_pages(
    State(state): State<AppState>,
    Extension(ex): Extension<Claims>,
    Json(page_info): Json<MsgPageCall>,
) -> Result<Json<Vec<Msg>>, StatusCode> {
    let member = super::rooms::is_member(&page_info.chatroom_id, &ex.id, &state.db)
        .await
        .map_err(|err| {
            eprintln!("Room membership lookup failed: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    if !member {
        return Err(StatusCode::UNAUTHORIZED);
    }

    if page_info.cursor.is_none() {
        let result = sqlx::query_as!(
            Msg,
            "SELECT
                m.id AS id,
                m.chatroom_id AS chatroom_id,
                m.user_id AS user_id,
                u.username AS username,
                m.content AS content
            FROM messages m
            INNER JOIN users u ON m.user_id = u.id
            WHERE m.chatroom_id = $1
            ORDER BY m.created_at DESC, m.id DESC
            LIMIT 50;",
            page_info.chatroom_id,
        )
        .fetch_all(&state.db)
        .await
        .map_err(|_| StatusCode::REQUEST_TIMEOUT)?;
        return Ok(Json(result));
    }

    let result = sqlx::query_as!(
        Msg,
        "SELECT
            m.id AS id,
            m.chatroom_id AS chatroom_id,
            m.user_id AS user_id,
            u.username AS username,
            m.content AS content
        FROM messages m
        INNER JOIN users u ON m.user_id = u.id
        WHERE m.chatroom_id = $1
        AND (
                (m.created_at, m.id) < (
                SELECT created_at, id
                FROM messages
                WHERE id = $2 AND chatroom_id = $1
            )
        )
        ORDER BY m.created_at DESC, m.id DESC
        LIMIT 50;",
        page_info.chatroom_id,
        page_info.cursor,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::REQUEST_TIMEOUT)?;

    Ok(Json(result))
}
