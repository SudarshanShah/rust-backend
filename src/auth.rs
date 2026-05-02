use async_trait::async_trait;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::RequestPartsExt;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use axum_extra::TypedHeader;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use crate::AppState;
use crate::config::AuthConfig;
use crate::errors::AppError;

// JWT Claims
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // store user id
    pub email: String,
    pub exp: usize,
}

#[async_trait]
impl FromRequestParts<AppState> for Claims {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState)
        -> Result<Self, Self::Rejection>
    {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthorized("Missing Auth token".to_string()))?;

        validate_token(bearer.token(), &state.auth_config)
    }
}

// Token generation
pub fn generate_token(
    user_id: i32,
    email: &str,
    config: &AuthConfig
) -> Result<String, AppError> {
    let expiry = chrono::Utc::now() + chrono::Duration::hours(config.jwt_expiry_hours);

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        exp: expiry.timestamp() as usize
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes())
    ).map_err(|e| AppError::InternalServerError(e.to_string()))
}

// Token validation
pub fn validate_token(token: &str, config: &AuthConfig) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &Validation::default()
    )
        .map(|data| data.claims)
        .map_err(|e| AppError::Unauthorized(e.to_string()))
}