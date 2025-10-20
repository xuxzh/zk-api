use axum::{
    routing::{get, post, put, delete},
    Router,
};
use std::sync::Arc;

use crate::{
    handlers,
    db::DbPool,
    config::Config,
};

pub struct AppState {
    pub pool: DbPool,
    pub config: Arc<Config>,
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            config: self.config.clone(),
        }
    }
}

pub fn create_routes(pool: DbPool, config: Config) -> Router {
    let state = AppState {
        pool,
        config: Arc::new(config),
    };
    
    Router::new()
        // API v1 路由
        .nest("/api/v1", create_v1_routes())
        
        // 健康检查（不需要版本控制）
        .route("/health", get(health_check))
        
        // 状态
        .with_state(state)
}

fn create_v1_routes() -> Router<AppState> {
    Router::new()
        // 认证相关路由
        .route("/auth/register", post(handlers::auth_handler::register))
        .route("/auth/login", post(handlers::auth_handler::login))
        
        // 用户相关路由
        .route("/users", post(handlers::user_handler::create_user))
        .route("/users", get(handlers::user_handler::list_users))
        .route("/users/:user_id", get(handlers::user_handler::get_user))
        .route("/users/:user_id", put(handlers::user_handler::update_user))
        .route("/users/:user_id", delete(handlers::user_handler::delete_user))
}

async fn health_check() -> &'static str {
    "OK"
}