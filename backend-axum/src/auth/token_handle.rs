use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use sqlx::types::Uuid;

use super::super::structs::claims::Claims;
use std::env;

pub fn valdiate_token(token: String) -> bool {
    dotenvy::dotenv().ok();

    let secret = env::var("SECRET").expect("secret is expected");
    let alg = Validation::new(Algorithm::HS256);

    let decode_key = match DecodingKey::from_secret(secret.as_bytes()) {
        Ok(str) => str,
        _ => {
            return false;
        }
    };

    decode::<Claims>(&token, &decode_key, &alg).is_ok()
}

pub fn get_token_claims(token: String) -> Option<Claims> {
    dotenvy::dotenv().ok();

    let secret = env::var("SECRET").expect("secret is expected");
    let alg = Validation::new(Algorithm::HS256);

    let decode_key = match DecodingKey::from_secret(secret.as_bytes()) {
        Ok(str) => str,
        _ => {
            return None;
        }
    };

    match decode::<Claims>(&token, &decode_key, &alg) {
        Ok(r) => return Some(r.claims),
        _ => return None,
    }
}

pub fn get_username_from_token(token: String) -> String {
    let claims: Claims = match get_token_claims(token) {
        Some(claim) => claim,
        _ => return String::from("no claims found"),
    };
    return claims.sub;
}

pub fn get_uuid_from_token(token: String) -> Option<Uuid> {
    let claims: Claims = match get_token_claims(token) {
        Some(claim) => claim,
        _ => return None,
    };
    return Some(claims.id);
}
