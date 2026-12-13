use super::token_handle::valdiate_token;
use crate::auth::token_handle::get_token_claims;
use axum::{extract::Request, http::StatusCode, middleware::Next, response::Response};

pub async fn auth_middleware(mut req: Request, next: Next) -> Result<Response, StatusCode> {
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|header| header.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !valdiate_token(token.to_string()) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let claims = get_token_claims(token.to_string()).unwrap();

    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
