use crate::structs::db_structs::users::{LogPayload, RegPayload, UserPass};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{
    Router,
    extract::{Json, State},
    routing::get,
};
use bcrypt::{DEFAULT_COST, hash};
use sqlx::types::Uuid;
use sqlx::{PgPool, error::ErrorKind};

use std::env;

use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};

use super::super::auth::token_handle;
use super::super::structs::appstate::AppState;
use super::super::structs::claims::Claims;

pub fn build_auth_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(reg))
        .route("/login", post(login))
        .route("/test_token", get(val_token))
}

async fn create_user(
    db: &PgPool,
    username: &String,
    pass: String,
) -> Result<Uuid, Box<dyn std::error::Error + Send + Sync>> {
    let mut tx = db.begin().await?;

    let uuid: Uuid = sqlx::query_scalar("INSERT INTO users (username) VALUES ($1) RETURNING id")
        .bind(username)
        .fetch_one(&mut *tx)
        .await?;

    let hashed_pass = tokio::task::spawn_blocking(move || hash(pass, DEFAULT_COST)).await??;

    sqlx::query("INSERT INTO users_passes(u_id , pass) VALUES ($1 , $2)")
        .bind(&uuid)
        .bind(hashed_pass)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(uuid)
}

async fn reg(
    State(app_state): State<AppState>,
    Json(load): Json<RegPayload>,
) -> Result<String, (StatusCode, String)> {
    let uuid = create_user(&app_state.db, &load.username, load.password)
        .await
        .map_err(|error| {
            if error
                .downcast_ref::<sqlx::Error>()
                .and_then(sqlx::Error::as_database_error)
                .is_some_and(|db_error| db_error.kind() == ErrorKind::UniqueViolation)
            {
                (StatusCode::BAD_REQUEST, "account already created".into())
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "registration failed".into(),
                )
            }
        })?;

    dotenvy::dotenv().ok();
    let sec = match env::var("SECRET") {
        Ok(some_str) => some_str,
        _ => "HIIIII".to_string(),
    };

    let claims = Claims {
        id: uuid,
        sub: load.username,
        exp: jsonwebtoken::get_current_timestamp() + 3600,
        iss: "chat-server".to_string(),
    };

    let encode_key = EncodingKey::from_secret(sec.as_bytes()).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from("error during encoding"),
        )
    })?;

    let token = encode(&Header::new(Algorithm::HS256), &claims, &encode_key).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from("error during encoding"),
        )
    })?;

    Ok(token)
}

async fn check_pass(
    username: &String,
    pass: String,
    db: &PgPool,
) -> Result<Option<Uuid>, Box<dyn std::error::Error + Send + Sync>> {
    //get password

    let fah = sqlx::query_as::<_, UserPass>(
        "SELECT u.u_id, u.pass FROM users_passes u JOIN users p ON p.id = u.u_id WHERE p.username = $1",
    )
    .bind(username)
    .fetch_optional(db)
    .await?;

    let Some(fah) = fah else {
        return Ok(None);
    };

    let is_valid = tokio::task::spawn_blocking(move || bcrypt::verify(pass, &fah.pass)).await??;

    if !is_valid {
        return Ok(None);
    }

    Ok(Some(fah.u_id))
}

async fn login(
    State(shiyat): State<AppState>,
    Json(load): Json<LogPayload>,
) -> Result<String, (StatusCode, String)> {
    //check login pass
    let is_mf_valid = check_pass(&load.username, load.password, &shiyat.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::from("oopsie")))?;

    let uuid = is_mf_valid.ok_or((StatusCode::UNAUTHORIZED, "wrong pass ban".to_string()))?;

    //create token
    dotenvy::dotenv().ok();
    let sec = match env::var("SECRET") {
        Ok(some_str) => some_str,
        _ => "HIIIII".to_string(),
    };

    let claims = Claims {
        id: uuid,
        sub: load.username,
        exp: jsonwebtoken::get_current_timestamp() + 3600,
        iss: "chat-server".to_string(),
    };

    let encode_key = EncodingKey::from_secret(sec.as_bytes()).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from("error during encoding"),
        )
    })?;

    let token = encode(&Header::new(Algorithm::HS256), &claims, &encode_key).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from("error during encoding"),
        )
    })?;

    Ok(token)
}

//essentially never used

async fn val_token(headers: HeaderMap) -> String {
    if let Some(token) = headers.get("authorization") {
        if let Ok(token_val) = token.to_str() {
            if token_handle::valdiate_token(token_val.to_string()) {
                println!("token is riyal");
            }
        }
    } else {
        return String::from("get a fucking token");
    }
    String::from("good token")
}
