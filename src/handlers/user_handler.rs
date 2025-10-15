use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use validator::Validate;
use uuid::Uuid;

use crate::{
    error::{ApiError, ApiResult},
    models::{User, UpdateUser},
    services::UserService,
    routes::AppState,
};

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(length(min = 3, max = 50))]
    pub username: String,
    
    #[validate(email)]
    pub email: String,
    
    #[validate(length(min = 6, max = 100))]
    pub password: String,
    
    #[validate(length(max = 100))]
    pub full_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(min = 3, max = 50))]
    pub username: Option<String>,
    
    #[validate(length(max = 100))]
    pub full_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub full_name: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserListResponse {
    pub users: Vec<UserResponse>,
    pub total: i64,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            full_name: user.full_name,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[axum::debug_handler]
pub async fn create_user(
    State(state): State<AppState>,
    Json(request): Json<CreateUserRequest>,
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

    let response = UserResponse::from(user);
    Ok((StatusCode::CREATED, Json(response)))
}

#[axum::debug_handler]
pub async fn get_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let user = UserService::get_user_by_id(&state.pool, user_id).await?;
    
    let response = UserResponse::from(user);
    Ok((StatusCode::OK, Json(response)))
}

#[axum::debug_handler]
pub async fn list_users(
    State(state): State<AppState>,
) -> ApiResult<impl IntoResponse> {
    let users = UserService::list_users(&state.pool, 100, 0).await?;
    let total = users.len() as i64;
    
    let response = UserListResponse {
        users: users.into_iter().map(UserResponse::from).collect(),
        total,
    };
    
    Ok((StatusCode::OK, Json(response)))
}

#[axum::debug_handler]
pub async fn update_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(request): Json<UpdateUserRequest>,
) -> ApiResult<impl IntoResponse> {
    request.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let update_data = UpdateUser {
        username: request.username,
        full_name: request.full_name,
    };

    let user = UserService::update_user(&state.pool, user_id, update_data).await?;
    
    let response = UserResponse::from(user);
    Ok((StatusCode::OK, Json(response)))
}

#[axum::debug_handler]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    UserService::delete_user(&state.pool, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}