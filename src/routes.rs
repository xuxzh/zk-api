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
        // 认证相关路由
        .route("/api/auth/register", post(handlers::auth_handler::register))
        .route("/api/auth/login", post(handlers::auth_handler::login))
        
        // 用户相关路由
        .route("/api/users", post(handlers::user_handler::create_user))
        .route("/api/users", get(handlers::user_handler::list_users))
        .route("/api/users/:user_id", get(handlers::user_handler::get_user))
        .route("/api/users/:user_id", put(handlers::user_handler::update_user))
        .route("/api/users/:user_id", delete(handlers::user_handler::delete_user))
        
        // 健康检查
        .route("/health", get(health_check))
        
        // 状态
        .with_state(state)
}

async fn health_check() -> &'static str {
    "OK"
}