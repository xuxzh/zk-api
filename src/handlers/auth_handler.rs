use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use validator::Validate;
use jsonwebtoken::{encode, Header, EncodingKey};
use chrono::{Utc, Duration};
use uuid::Uuid;

use crate::{
    error::{ApiError, ApiResult},
    response::ApiResponse,
    services::UserService,
    routes::AppState,
};

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    
    #[validate(length(min = 6))]
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub full_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user_id
    pub email: String,
    pub username: String,
    pub exp: i64,
    pub iat: i64,
}

#[axum::debug_handler]
pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> ApiResult<impl IntoResponse> {
    request.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let user = UserService::verify_password(&state.pool, request.email, request.password).await?;
    
    let now = Utc::now();
    let exp = now + Duration::seconds(state.config.jwt.expiration);
    
    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        username: user.username.clone(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt.secret.as_bytes()),
    ).map_err(|e| ApiError::JwtError(e.to_string()))?;

    let response = LoginResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        expires_in: state.config.jwt.expiration,
        user: UserInfo {
            id: user.id,
            username: user.username,
            email: user.email,
            full_name: user.full_name,
        },
    };

    Ok(Json(ApiResponse::success_with_message(response, "登录成功".to_string())))
}

#[axum::debug_handler]
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<crate::handlers::CreateUserRequest>,
) -> ApiResult<impl IntoResponse> {
    request.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let user = UserService::create_user(
        &state.pool,
        request.username,
        request.email,
        request.password,
        request.full_name,
    ).await?;

    let response = crate::handlers::UserResponse::from(user);
    Ok((StatusCode::CREATED, Json(ApiResponse::success_with_message(response, "注册成功".to_string()))))
}