use super::socket::ws_handler;
use crate::structs::appstate::AppState;
use crate::structs::claims::Claims;
use crate::structs::rooms::{InvRoom, Rooms};
use axum::extract::{Json, Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Extension, Router};
use sqlx::PgPool;
use sqlx::types::Uuid;

#[derive(Debug, serde::Deserialize)]
struct AcceptInviteQuery {
    room_id: Uuid,
}

fn database_error(err: sqlx::Error) -> StatusCode {
    eprintln!("Room database operation failed: {err}");
    StatusCode::INTERNAL_SERVER_ERROR
}

pub fn build_room_router() -> Router<AppState> {
    Router::new()
        .route("/get_rooms", get(get_rooms))
        .route("/get_pending_invites", get(get_pending_invites))
        .route("/connect_to_room/{room_id}", get(ws_handler))
        .route("/create_room/{room_name}", post(create_room))
        .route("/invite_to_room", post(invite_room)) //get room id from frontend client
        .route("/accept_invite", post(accept_invitation))
}

async fn get_rooms(
    State(appstate): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Rooms>>, StatusCode> {
    let rooms = sqlx::query_as!(
        Rooms,
        r#"
        SELECT cc.id, COALESCE(cc.name, 'Unnamed room') AS "name!"
        FROM chatroom_user c
        INNER JOIN chatroom cc ON c.chatroom_id = cc.id
        WHERE c.user_id = $1
        "#,
        claims.id
    )
    .fetch_all(&appstate.db)
    .await
    .map_err(database_error)?;

    Ok(Json(rooms))
}

async fn get_pending_invites(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Rooms>>, StatusCode> {
    let rooms = sqlx::query_as!(
        Rooms,
        r#"
        SELECT c.id, COALESCE(c.name, 'Unnamed room') AS "name!"
        FROM chatroom c
        WHERE EXISTS (
            SELECT 1 FROM pending_invites p
            WHERE p.chatroom_id = c.id AND p.user_id = $1
        )
        ORDER BY c.id
        "#,
        claims.id
    )
    .fetch_all(&state.db)
    .await
    .map_err(database_error)?;

    Ok(Json(rooms))
}

pub async fn is_member(room_id: &Uuid, user_id: &Uuid, db: &PgPool) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS(
            SELECT 1 FROM chatroom_user WHERE user_id = $1 AND chatroom_id = $2
        ) AS "exists!""#,
        user_id,
        room_id
    )
    .fetch_one(db)
    .await
}

async fn create_room(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(room_name): Path<String>,
) -> Result<Json<Rooms>, StatusCode> {
    let mut tx = state.db.begin().await.map_err(database_error)?;

    let new_room_uuid: Uuid = sqlx::query_scalar!(
        "INSERT INTO chatroom(name) VALUES($1) RETURNING id",
        room_name
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(database_error)?;

    sqlx::query!(
        "INSERT INTO chatroom_user(chatroom_id, user_id, perms ) VALUES($1, $2 , 1);",
        new_room_uuid,
        claims.id
    )
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;

    tx.commit().await.map_err(database_error)?;

    Ok(Json(Rooms::new(new_room_uuid, room_name)))
}

pub async fn purge_invites_to_room() {}

pub async fn invite_to_room(user_id: &Uuid, room_id: &Uuid, db: &PgPool) -> Result<(), StatusCode> {
    sqlx::query!(
        "INSERT INTO pending_invites(user_id , chatroom_id) VALUES ($1 , $2) ",
        user_id,
        room_id
    )
    .execute(db)
    .await
    .map_err(database_error)?;

    Ok(())
}

async fn invite_room(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(inv_body): Json<InvRoom>,
) -> Result<(), (StatusCode, String)> {
    // Room creators have perms = 1; ordinary members (perms = 2) cannot invite.
    let can_invite = sqlx::query_scalar!(
        r#"SELECT EXISTS(
            SELECT 1 FROM chatroom_user
            WHERE user_id = $1 AND chatroom_id = $2 AND perms = 1
        ) AS "exists!""#,
        claims.id,
        inv_body.room_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|err| (database_error(err), "database error".to_string()))?;

    if !can_invite {
        return Err((
            StatusCode::FORBIDDEN,
            "not allowed to invite to this room".to_string(),
        ));
    }

    let user_id: Uuid = sqlx::query_scalar!(
        "SELECT id FROM users WHERE username = $1;",
        inv_body.username
    )
    .fetch_one(&state.db)
    .await
    .map_err(|err| match err {
        sqlx::Error::RowNotFound => (StatusCode::NOT_FOUND, "user not found".to_string()),
        err => (database_error(err), "database error".to_string()),
    })?;

    invite_to_room(&user_id, &inv_body.room_id, &state.db)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong".to_string(),
            )
        })?;

    Ok(())
}

async fn accept_invitation(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(query): Query<AcceptInviteQuery>,
) -> Result<(), StatusCode> {
    let mut tx = state.db.begin().await.map_err(database_error)?;

    // Only the transaction that consumes the invitation can add membership.
    let consumed = sqlx::query!(
        "DELETE FROM pending_invites WHERE user_id = $1 AND chatroom_id = $2 ;",
        &claims.id,
        &query.room_id
    )
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;

    if consumed.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    sqlx::query!(
        "INSERT INTO chatroom_user(chatroom_id, user_id, perms ) VALUES($1, $2 , 2);",
        &query.room_id,
        &claims.id
    )
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;

    tx.commit().await.map_err(database_error)?;

    Ok(())
}
