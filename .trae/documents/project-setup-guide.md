# Rust Axum RBAC 后端项目初始化指南

## 1. 环境准备

### 1.1 系统要求
- Rust 1.75.0 或更高版本
- PostgreSQL 15 或更高版本
- Cargo 包管理器

### 1.2 数据库配置
根据技术架构文档，数据库连接信息：
- 主机: `117.72.9.101`
- 端口: `5432`
- 用户名: `postgres`
- 密码: `I*P*!`
- 数据库名: `axum_rbac`

## 2. 项目初始化步骤

### 2.1 创建新项目
```bash
cargo new axum-rbac-backend
cd axum-rbac-backend
```

### 2.2 添加依赖项
在 `Cargo.toml` 中添加以下依赖：

```toml
[package]
name = "axum-rbac-backend"
version = "0.1.0"
edition = "2021"

[dependencies]
# Web框架
axum = "0.7"
tokio = { version = "1.35", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }

# 数据库
diesel = { version = "2.1", features = ["postgres", "uuid", "chrono", "r2d2"] }
deadpool-diesel = "0.5"

# 认证和授权
jsonwebtoken = "9.2"
bcrypt = "0.15"

# 序列化
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# UUID和日期时间
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }

# 错误处理
thiserror = "1.0"
anyhow = "1.0"

# 配置管理
dotenvy = "0.15"

# 日志
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# 验证
validator = { version = "0.16", features = ["derive"] }

# HTTP客户端
reqwest = { version = "0.11", features = ["json"] }

[dev-dependencies]
hyper = "1.0"
```

### 2.3 项目结构
创建以下目录结构：

```
axum-rbac-backend/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config.rs
│   ├── error.rs
│   ├── middleware/
│   │   ├── auth.rs
│   │   ├── cors.rs
│   │   └── mod.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   ├── role.rs
│   │   ├── permission.rs
│   │   └── auth.rs
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   ├── user.rs
│   │   ├── role.rs
│   │   └── permission.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── auth_service.rs
│   │   ├── user_service.rs
│   │   ├── role_service.rs
│   │   └── permission_service.rs
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── user_repo.rs
│   │   ├── role_repo.rs
│   │   └── permission_repo.rs
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── jwt.rs
│   │   ├── password.rs
│   │   └── response.rs
│   └── schema.rs
├── migrations/
├── .env
├── .env.example
├── diesel.toml
└── Cargo.toml
```

### 2.4 环境配置
创建 `.env` 文件：

```bash
# 服务器配置
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
RUST_LOG=debug

# 数据库配置
DATABASE_URL=postgres://postgres:I*P*!@117.72.9.101:5432/axum_rbac
DB_MAX_CONNECTIONS=20
DB_TIMEOUT_SECONDS=30

# JWT配置
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
JWT_ACCESS_TOKEN_EXPIRES_IN=3600
JWT_REFRESH_TOKEN_EXPIRES_IN=604800

# 安全配置
BCRYPT_COST=12
PASSWORD_MIN_LENGTH=8

# CORS配置
CORS_ALLOWED_ORIGINS=http://localhost:3000,http://localhost:8080
CORS_ALLOWED_METHODS=GET,POST,PUT,DELETE,OPTIONS
CORS_ALLOWED_HEADERS=Content-Type,Authorization
```

### 2.5 Diesel配置
创建 `diesel.toml` 文件：

```toml
[print_schema]
file = "src/schema.rs"

[migrations_directory]
dir = "migrations"
```

## 3. 数据库初始化

### 3.1 创建数据库
```bash
# 使用psql连接到PostgreSQL
psql -h 117.72.9.101 -p 5432 -U postgres

# 创建数据库
CREATE DATABASE axum_rbac;
\q
```

### 3.2 创建迁移文件
```bash
# 安装diesel CLI
cargo install diesel_cli --no-default-features --features postgres

# 创建迁移
diesel migration generate create_users
diesel migration generate create_roles
diesel migration generate create_permissions
diesel migration generate create_user_roles
diesel migration generate create_role_permissions
diesel migration generate insert_default_data
```

### 3.3 编写迁移脚本
根据技术架构文档中的DDL语句，在对应的迁移文件中添加SQL语句。

### 3.4 运行迁移
```bash
diesel migration run
```

## 4. 核心代码实现

### 4.1 主程序入口
创建 `src/main.rs`：

```rust
use axum::Router;
use dotenvy::dotenv;
use std::net::SocketAddr;
use tracing_subscriber;

mod config;
mod error;
mod handlers;
mod middleware;
mod models;
mod repository;
mod services;
mod utils;

use crate::config::Config;
use crate::middleware::cors::cors_layer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载环境变量
    dotenv().ok();
    
    // 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    
    // 加载配置
    let config = Config::from_env()?;
    
    // 初始化数据库连接池
    let db_pool = repository::init_db_pool(&config.database_url, config.db_max_connections)?;
    
    // 构建路由
    let app = Router::new()
        .merge(handlers::auth::routes())
        .merge(handlers::user::routes())
        .merge(handlers::role::routes())
        .merge(handlers::permission::routes())
        .layer(cors_layer(&config.cors_allowed_origins))
        .with_state(db_pool);
    
    // 绑定地址
    let addr = SocketAddr::from(([127, 0, 0, 1], config.server_port));
    
    tracing::info!("服务器启动在: {}", addr);
    
    // 启动服务器
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

### 4.2 配置文件
创建 `src/config.rs`：

```rust
use serde::Deserialize;
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub db_max_connections: usize,
    pub jwt_secret: String,
    pub jwt_access_token_expires_in: i64,
    pub jwt_refresh_token_expires_in: i64,
    pub bcrypt_cost: u32,
    pub cors_allowed_origins: Vec<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Config {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            server_port: env::var("SERVER_PORT")?.parse()?,
            database_url: env::var("DATABASE_URL")?,
            db_max_connections: env::var("DB_MAX_CONNECTIONS").unwrap_or_else(|_| "20".to_string()).parse()?,
            jwt_secret: env::var("JWT_SECRET")?,
            jwt_access_token_expires_in: env::var("JWT_ACCESS_TOKEN_EXPIRES_IN")?.parse()?,
            jwt_refresh_token_expires_in: env::var("JWT_REFRESH_TOKEN_EXPIRES_IN")?.parse()?,
            bcrypt_cost: env::var("BCRYPT_COST").unwrap_or_else(|_| "12".to_string()).parse()?,
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS")?
                .split(',')
                .map(|s| s.trim().to_string())
                .collect(),
        })
    }
}
```

## 5. 测试验证

### 5.1 健康检查
```bash
curl -X GET http://localhost:8080/health
```

### 5.2 用户注册测试
```bash
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "Test123!@#",
    "name": "测试用户",
    "phone": "+86-13800000000"
  }'
```

### 5.3 用户登录测试
```bash
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "Test123!@#"
  }'
```

## 6. 开发建议

### 6.1 代码规范
- 使用 `cargo fmt` 格式化代码
- 使用 `cargo clippy` 检查代码质量
- 添加适当的注释和文档

### 6.2 测试覆盖
- 编写单元测试
- 编写集成测试
- 使用 `cargo test` 运行测试

### 6.3 性能优化
- 使用 `cargo build --release` 构建发布版本
- 监控数据库查询性能
- 使用连接池管理数据库连接

### 6.4 安全加固
- 定期更新依赖包
- 使用 `cargo audit` 检查安全漏洞
- 配置适当的CORS策略
- 实施请求频率限制

## 7. 部署准备

### 7.1 构建发布版本
```bash
cargo build --release
```

### 7.2 环境变量配置
确保生产环境的 `.env` 文件包含正确的配置：
- 修改 `JWT_SECRET` 为强密钥
- 配置正确的数据库连接信息
- 设置适当的CORS源
- 配置日志级别为 `info` 或 `warn`

### 7.3 数据库备份
建立定期数据库备份策略，确保数据安全。

## 8. 后续开发计划

根据产品需求文档，后续需要实现：
1. 完整的RBAC权限验证逻辑
2. 用户管理功能
3. 角色管理功能
4. 权限管理功能
5. 审计日志功能
6. API文档生成
7. 性能监控和指标收集

按照本指南完成初始化后，您就可以开始根据产品需求文档和技术架构文档进行具体功能的开发了。