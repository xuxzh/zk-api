use axum::{
    extract::{Path, Query, State},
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
    response::{ApiResponse, PaginatedResponse},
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
pub struct ListUsersQuery {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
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
    Ok((StatusCode::CREATED, Json(ApiResponse::success_with_message(response, "用户创建成功".to_string()))))
}

#[axum::debug_handler]
pub async fn get_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let user = UserService::get_user_by_id(&state.pool, user_id).await?;
    
    let response = UserResponse::from(user);
    Ok(Json(ApiResponse::success(response)))
}

#[axum::debug_handler]
pub async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> ApiResult<impl IntoResponse> {
    tracing::debug!("list_users called with query: {:?}", query);
    
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);
    
    // 确保分页参数有效
    if page < 1 || page_size < 1 || page_size > 100 {
        tracing::error!("Invalid pagination parameters: page={}, page_size={}", page, page_size);
        return Err(ApiError::BadRequest("无效的分页参数".to_string()));
    }
    
    let offset = (page - 1) * page_size;
    
    tracing::debug!("Fetching users with page_size={}, offset={}", page_size, offset);
    
    let users = UserService::list_users(&state.pool, page_size, offset).await
        .map_err(|e| {
            tracing::error!("Failed to list users: {:?}", e);
            e
        })?;
    
    let total = UserService::count_users(&state.pool).await
        .map_err(|e| {
            tracing::error!("Failed to count users: {:?}", e);
            e
        })?;
    
    let user_responses: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    
    tracing::debug!("Successfully fetched {} users, total count: {}", user_responses.len(), total);
    
    Ok(Json(PaginatedResponse::new(user_responses, page, page_size, total)))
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
    Ok(Json(ApiResponse::success_with_message(response, "用户更新成功".to_string())))
}

#[axum::debug_handler]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    UserService::delete_user(&state.pool, user_id).await?;
    Ok(Json(ApiResponse::success_empty_with_message("用户删除成功".to_string())))
}