// controllers/auth_controller.rs
use crate::config::app_state::AppState;
use crate::models::user::User;
use argon2::{Algorithm, Argon2, Params, Version};
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use base64::Engine;
use jsonwebtoken::{
    decode, encode, Algorithm as JwtAlg, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;

const TOKEN_TTL_SECS: i64 = 3600;

#[derive(Deserialize)]
pub struct LoginDto {
    pub email: Option<String>,
    pub password: Option<String>,
}

#[derive(Serialize)]
struct Claims {
    id: String,
    email: String,
    username: String,
    exp: usize,
    iss: String,
    aud: String,
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn jwt_secret() -> String {
    env::var("JWT_SECRET").expect("JWT_SECRET missing from .env")
}

fn jwt_issuer() -> String {
    env::var("JWT_ISSUER").unwrap_or_else(|_| "DataEntryApp".into())
}

fn jwt_audience() -> String {
    env::var("JWT_AUDIENCE").unwrap_or_else(|_| "DataEntryApp".into())
}

fn token_cookie(value: &str, max_age: i64) -> String {
    // Set COOKIE_SECURE=true when serving over HTTPS.
    let secure = if env::var("COOKIE_SECURE").is_ok_and(|v| v == "true") {
        "; Secure"
    } else {
        ""
    };
    format!("token={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure}")
}

pub async fn login(State(state): State<AppState>, Json(dto): Json<LoginDto>) -> Response {
    let (email, password) = match (dto.email, dto.password) {
        (Some(e), Some(p)) if !e.trim().is_empty() && !p.trim().is_empty() => (e, p),
        _ => return error(StatusCode::BAD_REQUEST, "Email and password required"),
    };

    let found: Result<Option<User>, sqlx::Error> = sqlx::query_as(
        "SELECT id, username, email, password_hash FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.pg)
    .await;

    let user = match found {
        Ok(Some(user)) => user,
        Ok(None) => return error(StatusCode::UNAUTHORIZED, "invalid email or password"),
        Err(e) => {
            eprintln!("login query failed: {e}");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "database error");
        }
    };

    // Argon2 is CPU heavy, so keep it off the async worker threads.
    let hash = user.password_hash.clone();
    let verified = tokio::task::spawn_blocking(move || verify_argon2(&hash, &password))
        .await
        .unwrap_or(false);
    if !verified {
        return error(StatusCode::UNAUTHORIZED, "invalid email or password");
    }

    let Ok(token) = sign_token(&user) else {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "failed to sign token");
    };

    (
        [(header::SET_COOKIE, token_cookie(&token, TOKEN_TTL_SECS))],
        Json(json!({
            "user": { "id": user.id, "username": user.username, "email": user.email },
            "token": token,
        })),
    )
        .into_response()
}

pub async fn me(headers: HeaderMap) -> Response {
    let Some(claims) = verify_token(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    Json(json!({
        "user": {
            "id": claims["id"],
            "username": claims["username"],
            "email": claims["email"],
        }
    }))
    .into_response()
}

pub async fn logout() -> Response {
    (
        [(header::SET_COOKIE, token_cookie("", 0))],
        Json(json!({ "message": "Logged out" })),
    )
        .into_response()
}

/// Middleware: rejects requests that don't carry a valid token.
pub async fn require_auth(request: Request, next: Next) -> Response {
    if verify_token(request.headers()).is_none() {
        return error(StatusCode::UNAUTHORIZED, "unauthorized");
    }
    next.run(request).await
}

fn verify_token(headers: &HeaderMap) -> Option<Value> {
    let token = extract_token(headers)?;
    let key = DecodingKey::from_secret(jwt_secret().as_bytes()).ok()?;
    let mut validation = Validation::new(JwtAlg::HS256);
    validation.set_audience(&[jwt_audience()]);
    validation.set_issuer(&[jwt_issuer()]);

    decode::<Value>(&token, &key, &validation)
        .ok()
        .map(|data| data.claims)
}

fn extract_token(headers: &HeaderMap) -> Option<String> {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    let cookie = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(';').find_map(|part| part.trim().strip_prefix("token=")));

    bearer.or(cookie).map(str::to_string)
}

fn verify_argon2(phc: &str, password: &str) -> bool {
    // PHC string: $argon2id$v=19$m=65536,t=3,p=4$<salt>$<hash>
    let parts: Vec<&str> = phc.split('$').collect();
    if parts.len() != 6 {
        return false;
    }

    let variant = match parts[1] {
        "argon2id" => Algorithm::Argon2id,
        "argon2i" => Algorithm::Argon2i,
        "argon2d" => Algorithm::Argon2d,
        _ => return false,
    };

    let (mut m, mut t, mut p) = (65536u32, 3u32, 4u32);
    for (k, v) in parts[3].split(',').filter_map(|kv| kv.split_once('=')) {
        match k {
            "m" => m = v.parse().unwrap_or(m),
            "t" => t = v.parse().unwrap_or(t),
            "p" => p = v.parse().unwrap_or(p),
            _ => {}
        }
    }

    let (Ok(salt), Ok(expected)) = (b64_decode(parts[4]), b64_decode(parts[5])) else {
        return false;
    };
    let Ok(params) = Params::new(m, t, p, Some(expected.len())) else {
        return false;
    };

    let mut out = vec![0u8; expected.len()];
    if Argon2::new(variant, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), &salt, &mut out)
        .is_err()
    {
        return false;
    }

    // constant-time compare
    out.iter()
        .zip(&expected)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

fn b64_decode(s: &str) -> Result<Vec<u8>, base64::DecodeError> {
    // PHC strings (Konscious, argon2 crate, etc.) use standard base64, often unpadded.
    if s.contains('=') {
        STANDARD.decode(s)
    } else {
        STANDARD_NO_PAD.decode(s)
    }
}

fn sign_token(u: &User) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        id: u.id.to_string(),
        email: u.email.clone(),
        username: u.username.clone(),
        exp: (chrono::Utc::now().timestamp() + TOKEN_TTL_SECS) as usize,
        iss: jwt_issuer(),
        aud: jwt_audience(),
    };

    encode(
        &Header::new(JwtAlg::HS256),
        &claims,
        &EncodingKey::from_secret(jwt_secret().as_bytes())?,
    )
}