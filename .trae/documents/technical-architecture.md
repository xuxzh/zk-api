## 1. 架构设计

### 1.1 整体架构概览

```mermaid
graph TD
    A[客户端应用] --> B[Axum Web服务器]
    B --> C[中间件层]
    C --> D[认证中间件]
    C --> E[授权中间件]
    C --> F[日志中间件]
    D --> G[服务层]
    E --> G
    G --> H[用户服务]
    G --> I[角色服务]
    G --> J[权限服务]
    G --> K[认证服务]
    
    H --> L[数据访问层]
    I --> L
    J --> L
    K --> L
    
    L --> M{Diesel ORM}
    L --> N{SQLx直连}
    
    M --> O[PostgreSQL数据库]
    N --> O

    subgraph "Web层"
        B
        C
        D
        E
        F
    end

    subgraph "业务逻辑层"
        G
        H
        I
        J
        K
    end

    subgraph "数据访问层"
        L
    end

    subgraph "数据持久化层"
        M
        N
        O
    end
```

### 1.2 Diesel ORM架构详细图

```mermaid
graph TD
    A[客户端应用] --> B[Axum Web服务器]
    B --> C[中间件层]
    C --> D[认证中间件]
    C --> E[授权中间件]
    C --> F[日志中间件]
    D --> G[服务层]
    E --> G
    G --> H[用户服务]
    G --> I[角色服务]
    G --> J[权限服务]
    G --> K[认证服务]
    H --> L[Diesel ORM]
    I --> L
    J --> L
    K --> L
    L --> M[deadpool-diesel连接池]
    M --> N[PostgreSQL数据库]

    subgraph "Web层"
        B
        C
        D
        E
        F
    end

    subgraph "业务逻辑层"
        G
        H
        I
        J
        K
    end

    subgraph "数据访问层"
        L
        M
    end

    subgraph "数据存储层"
        N
    end
```

### 1.3 SQLx直连架构详细图

```mermaid
graph TD
    A[客户端应用] --> B[Axum Web服务器]
    B --> C[中间件层]
    C --> D[认证中间件]
    C --> E[授权中间件]
    C --> F[日志中间件]
    D --> G[服务层]
    E --> G
    G --> H[用户服务]
    G --> I[角色服务]
    G --> J[权限服务]
    G --> K[认证服务]
    H --> L[SQLx数据访问层]
    I --> L
    J --> L
    K --> L
    L --> M[SQLx连接池]
    M --> N[PostgreSQL数据库]

    subgraph "Web层"
        B
        C
        D
        E
        F
    end

    subgraph "业务逻辑层"
        G
        H
        I
        J
        K
    end

    subgraph "数据层"
        L
        M
        N
    end
```

## 2. 技术栈描述

### 2.1 Diesel ORM方案（推荐）

- **后端框架**: Rust + Axum@0.7
- **数据库**: PostgreSQL@15
- **ORM框架**: Diesel@2.1
- **数据库连接池**: deadpool-diesel@0.5
- **认证**: jsonwebtoken@9.2
- **密码哈希**: bcrypt@0.15
- **序列化**: serde@1.0 + serde_json@1.0
- **环境配置**: dotenvy@0.15
- **日志**: tracing@0.1 + tracing-subscriber@0.3
- **错误处理**: thiserror@1.0
- **异步运行时**: tokio@1.35
- **HTTP客户端**: reqwest@0.11

### 2.2 SQLx直连方案（替代）

- **后端框架**: Rust + Axum@0.7
- **数据库**: PostgreSQL@15
- **数据库驱动**: sqlx@0.7
- **数据库连接池**: sqlx@0.7（内置连接池）
- **认证**: jsonwebtoken@9.2
- **密码哈希**: bcrypt@0.15
- **序列化**: serde@1.0 + serde_json@1.0
- **环境配置**: dotenvy@0.15
- **日志**: tracing@0.1 + tracing-subscriber@0.3
- **错误处理**: thiserror@1.0
- **异步运行时**: tokio@1.35
- **HTTP客户端**: reqwest@0.11

### 2.3 技术方案对比

| 特性 | Diesel ORM | SQLx直连 |
|------|------------|----------|
| **类型安全** | ✅ 编译时检查 | ✅ 编译时检查 |
| **学习曲线** | 中等（需要学习DSL） | 较低（标准SQL） |
| **性能** | 优秀（零成本抽象） | 优秀（直接SQL） |
| **灵活性** | 中等（受ORM限制） | 高（完全SQL控制） |
| **迁移管理** | ✅ 内置迁移系统 | ❌ 需手动管理 |
| **查询构建** | DSL构建器 | 手写SQL |
| **编译时验证** | ✅ 模式验证 | ✅ SQL验证 |
| **异步支持** | ❌（同步ORM） | ✅ 原生异步 |
| **数据库支持** | PostgreSQL/MySQL/SQLite | PostgreSQL/MySQL/SQLite/MariaDB |

**选择建议**：
- **新项目推荐Diesel**：类型安全好，迁移管理完善，适合复杂业务逻辑
- **性能敏感或复杂查询推荐SQLx**：SQL更灵活，异步性能更好，适合高并发场景
- **团队SQL经验丰富可选SQLx**：可以充分利用SQL优化经验

## 3. 路由定义

| 路由 | 方法 | 描述 | 权限要求 |
|------|------|------|----------|
| /api/auth/register | POST | 用户注册 | 公开 |
| /api/auth/login | POST | 用户登录 | 公开 |
| /api/auth/refresh | POST | 刷新令牌 | 需要刷新令牌 |
| /api/auth/logout | POST | 用户登出 | 需要访问令牌 |
| /api/users | GET | 获取用户列表 | 管理员及以上 |
| /api/users/:id | GET | 获取用户信息 | 本人或管理员 |
| /api/users/:id | PUT | 更新用户信息 | 本人或管理员 |
| /api/users/:id | DELETE | 删除用户 | 超级管理员 |
| /api/users/:id/status | PATCH | 更新用户状态 | 管理员及以上 |
| /api/roles | GET | 获取角色列表 | 管理员及以上 |
| /api/roles | POST | 创建角色 | 超级管理员 |
| /api/roles/:id | PUT | 更新角色 | 超级管理员 |
| /api/roles/:id | DELETE | 删除角色 | 超级管理员 |
| /api/roles/:id/permissions | PUT | 分配角色权限 | 超级管理员 |
| /api/permissions | GET | 获取权限列表 | 管理员及以上 |
| /api/permissions | POST | 创建权限 | 超级管理员 |
| /api/permissions/:id | PUT | 更新权限 | 超级管理员 |
| /api/permissions/:id | DELETE | 删除权限 | 超级管理员 |
| /api/resources/:resource | GET | 访问受保护资源 | 根据资源权限 |

## 4. API定义

### 4.1 认证相关API

#### 用户注册
```
POST /api/auth/register
```

请求体：
```json
{
  "email": "user@example.com",
  "password": "secure_password",
  "name": "用户名",
  "phone": "+86-13800000000"
}
```

响应：
```json
{
  "success": true,
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "name": "用户名",
    "created_at": "2024-01-01T00:00:00Z"
  },
  "message": "注册成功"
}
```

#### 用户登录
```
POST /api/auth/login
```

请求体：
```json
{
  "email": "user@example.com",
  "password": "secure_password"
}
```

响应：
```json
{
  "success": true,
  "data": {
    "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "expires_in": 3600,
    "token_type": "Bearer",
    "user": {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "email": "user@example.com",
      "name": "用户名",
      "roles": ["user"]
    }
  }
}
```

### 4.2 用户管理API

#### 获取用户列表
```
GET /api/users?page=1&page_size=10&search=keyword&status=active
```

响应：
```json
{
  "success": true,
  "data": {
    "items": [
      {
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "email": "user@example.com",
        "name": "用户名",
        "status": "active",
        "roles": ["user"],
        "created_at": "2024-01-01T00:00:00Z",
        "updated_at": "2024-01-01T00:00:00Z"
      }
    ],
    "total": 100,
    "page": 1,
    "page_size": 10
  }
}
```

## 5. 服务器架构

### 5.1 Diesel ORM架构

```mermaid
graph TD
    A[HTTP请求] --> B[路由分发]
    B --> C[中间件处理]
    C --> D[认证检查]
    C --> E[授权检查]
    C --> F[参数验证]
    D --> G[控制器层]
    E --> G
    F --> G
    G --> H[服务层]
    H --> I[用户服务]
    H --> J[角色服务]
    H --> K[权限服务]
    I --> L[数据访问层]
    J --> L
    K --> L
    L --> M[数据库连接池]
    M --> N[PostgreSQL]

    subgraph "Web层"
        B
        C
        D
        E
        F
    end

    subgraph "业务层"
        G
        H
        I
        J
        K
    end

    subgraph "数据层"
        L
        M
        N
    end
```

### 5.2 SQLx直连架构

```mermaid
graph TD
    A[HTTP请求] --> B[路由分发]
    B --> C[中间件处理]
    C --> D[认证检查]
    C --> E[授权检查]
    C --> F[参数验证]
    D --> G[控制器层]
    E --> G
    F --> G
    G --> H[服务层]
    H --> I[用户服务]
    H --> J[角色服务]
    H --> K[权限服务]
    I --> L[SQLx数据访问层]
    J --> L
    K --> L
    L --> M[SQLx连接池]
    M --> N[PostgreSQL]

    subgraph "Web层"
        B
        C
        D
        E
        F
    end

    subgraph "业务层"
        G
        H
        I
        J
        K
    end

    subgraph "数据层"
        L
        M
        N
    end
```

### 5.3 SQLx数据库连接配置

```rust
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};
use std::time::Duration;

pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_lifetime: Duration,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            host: "117.72.9.101".to_string(),
            port: 5432,
            database: "rbac_system".to_string(),
            username: "postgres".to_string(),
            password: "I*P%!".to_string(),
            max_connections: 20,
            min_connections: 5,
            acquire_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(600),
            max_lifetime: Duration::from_secs(1800),
        }
    }
}

pub async fn create_connection_pool(config: &DatabaseConfig) -> Result<Pool<Postgres>, sqlx::Error> {
    let database_url = format!(
        "postgresql://{}:{}@{}:{}/{}",
        config.username, config.password, config.host, config.port, config.database
    );

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(config.acquire_timeout)
        .idle_timeout(config.idle_timeout)
        .max_lifetime(config.max_lifetime)
        .connect(&database_url)
        .await?;

    Ok(pool)
}
```

## 6. 数据模型

### 6.1 数据库实体关系图

```mermaid
erDiagram
    USERS ||--o{ USER_ROLES : has
    ROLES ||--o{ USER_ROLES : assigned_to
    ROLES ||--o{ ROLE_PERMISSIONS : has
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : assigned_to

    USERS {
        UUID id PK
        VARCHAR email UK
        VARCHAR password_hash
        VARCHAR name
        VARCHAR phone
        VARCHAR status
        TIMESTAMP created_at
        TIMESTAMP updated_at
    }

    ROLES {
        UUID id PK
        VARCHAR name UK
        VARCHAR description
        VARCHAR level
        TIMESTAMP created_at
        TIMESTAMP updated_at
    }

    PERMISSIONS {
        UUID id PK
        VARCHAR name UK
        VARCHAR resource
        VARCHAR action
        VARCHAR description
        TIMESTAMP created_at
    }

    USER_ROLES {
        UUID id PK
        UUID user_id FK
        UUID role_id FK
        TIMESTAMP assigned_at
    }

    ROLE_PERMISSIONS {
        UUID id PK
        UUID role_id FK
        UUID permission_id FK
        TIMESTAMP assigned_at
    }
```

### 6.2 数据定义语言

#### 用户表
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    phone VARCHAR(20),
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'suspended')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_status ON users(status);
```

#### 角色表
```sql
CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(50) UNIQUE NOT NULL,
    description TEXT,
    level VARCHAR(20) NOT NULL CHECK (level IN ('super_admin', 'admin', 'user', 'guest')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_roles_name ON roles(name);
CREATE INDEX idx_roles_level ON roles(level);
```

#### 权限表
```sql
CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) UNIQUE NOT NULL,
    resource VARCHAR(100) NOT NULL,
    action VARCHAR(50) NOT NULL,
    description TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_permissions_name ON permissions(name);
CREATE INDEX idx_permissions_resource ON permissions(resource);
CREATE UNIQUE INDEX idx_permissions_resource_action ON permissions(resource, action);
```

#### 用户角色关联表
```sql
CREATE TABLE user_roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id, role_id)
);

CREATE INDEX idx_user_roles_user_id ON user_roles(user_id);
CREATE INDEX idx_user_roles_role_id ON user_roles(role_id);
```

#### 角色权限关联表
```sql
CREATE TABLE role_permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    assigned_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(role_id, permission_id)
);

CREATE INDEX idx_role_permissions_role_id ON role_permissions(role_id);
CREATE INDEX idx_role_permissions_permission_id ON role_permissions(permission_id);
```

### 6.3 初始化数据

```sql
-- 插入默认角色
INSERT INTO roles (name, description, level) VALUES
('super_admin', '超级管理员，拥有所有权限', 'super_admin'),
('admin', '管理员，可以管理用户和角色', 'admin'),
('user', '普通用户，具有基本权限', 'user'),
('guest', '访客，只能访问公开资源', 'guest');

-- 插入默认权限
INSERT INTO permissions (name, resource, action, description) VALUES
('user_create', 'users', 'create', '创建用户'),
('user_read', 'users', 'read', '读取用户信息'),
('user_update', 'users', 'update', '更新用户信息'),
('user_delete', 'users', 'delete', '删除用户'),
('role_create', 'roles', 'create', '创建角色'),
('role_read', 'roles', 'read', '读取角色信息'),
('role_update', 'roles', 'update', '更新角色信息'),
('role_delete', 'roles', 'delete', '删除角色'),
('permission_create', 'permissions', 'create', '创建权限'),
('permission_read', 'permissions', 'read', '读取权限信息'),
('permission_update', 'permissions', 'update', '更新权限信息'),
('permission_delete', 'permissions', 'delete', '删除权限');

-- 为超级管理员分配所有权限
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r, permissions p WHERE r.name = 'super_admin';

-- 为管理员分配用户和角色管理权限
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r, permissions p 
WHERE r.name = 'admin' AND p.resource IN ('users', 'roles') AND p.action IN ('read', 'create', 'update');

-- 为用户分配读取权限
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r, permissions p 
WHERE r.name = 'user' AND p.resource IN ('users') AND p.action IN ('read') AND p.name = 'user_read';
```

## 7. SQLx方案实现步骤

### 7.1 依赖配置（Cargo.toml）
```toml
[dependencies]
# Web框架
axum = "0.7"
tokio = { version = "1.35", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }

# 数据库
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono"] }

# 工具库
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
bcrypt = "0.15"
jsonwebtoken = "9.2"
dotenvy = "0.15"
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# 工具
anyhow = "1.0"
config = "0.13"
```

### 7.2 环境变量配置（.env）
```bash
# 数据库配置
DATABASE_URL=postgresql://postgres:I*P*!@117.72.9.101:5432/rbac_system
DB_HOST=117.72.9.101
DB_PORT=5432
DB_NAME=rbac_system
DB_USER=postgres
DB_PASSWORD=I*P*!
DB_MAX_CONNECTIONS=20
DB_MIN_CONNECTIONS=5

# JWT配置
JWT_SECRET=your-secret-key-here
JWT_EXPIRATION=3600
JWT_REFRESH_EXPIRATION=604800

# 服务器配置
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
RUST_LOG=info
```

### 7.3 数据库连接管理
```rust
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};
use std::time::Duration;

pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

impl DatabaseConfig {
    pub fn from_env() -> Self {
        Self {
            host: std::env::var("DB_HOST").unwrap_or_else(|_| "117.72.9.101".to_string()),
            port: std::env::var("DB_PORT").unwrap_or_else(|_| "5432".to_string()).parse().unwrap(),
            database: std::env::var("DB_NAME").unwrap_or_else(|_| "rbac_system".to_string()),
            username: std::env::var("DB_USER").unwrap_or_else(|_| "postgres".to_string()),
            password: std::env::var("DB_PASSWORD").unwrap_or_else(|_| "I*P*!".to_string()),
            max_connections: std::env::var("DB_MAX_CONNECTIONS").unwrap_or_else(|_| "20".to_string()).parse().unwrap(),
            min_connections: std::env::var("DB_MIN_CONNECTIONS").unwrap_or_else(|_| "5".to_string()).parse().unwrap(),
        }
    }
}

pub async fn create_pool(config: &DatabaseConfig) -> Result<Pool<Postgres>, sqlx::Error> {
    let database_url = format!(
        "postgresql://{}:{}@{}:{}/{}",
        config.username, config.password, config.host, config.port, config.database
    );

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .connect(&database_url)
        .await?;

    Ok(pool)
}
```

### 7.4 项目结构（SQLx方案）
```
src/
├── main.rs                 # 应用入口
├── config.rs              # 配置管理
├── error.rs               # 错误处理
├── models/                # 数据模型
│   ├── mod.rs
│   ├── user.rs
│   ├── role.rs
│   └── permission.rs
├── services/              # 业务逻辑层
│   ├── mod.rs
│   ├── auth_service.rs
│   ├── user_service.rs
│   ├── role_service.rs
│   └── permission_service.rs
├── handlers/              # HTTP处理器
│   ├── mod.rs
│   ├── auth_handler.rs
│   ├── user_handler.rs
│   ├── role_handler.rs
│   └── permission_handler.rs
├── middleware/            # 中间件
│   ├── mod.rs
│   ├── auth.rs
│   └── cors.rs
├── db/                    # 数据库相关
│   ├── mod.rs
│   ├── connection.rs      # 连接管理
│   └── migrations/        # 迁移文件
│       ├── 001_create_tables.sql
│       └── 002_insert_initial_data.sql
└── utils/                 # 工具函数
    ├── mod.rs
    ├── jwt.rs
    └── validation.rs
```

## 8. 安全配置

### 8.1 JWT配置
- 算法：HS256
- 访问令牌过期时间：1小时
- 刷新令牌过期时间：7天
- 密钥：使用环境变量配置

### 8.2 密码安全
- 使用bcrypt进行密码哈希
- 工作因子：12
- 最小密码长度：8位
- 必须包含大小写字母、数字和特殊字符

### 8.3 CORS配置
- 允许的源：根据环境配置
- 允许的头部：Content-Type, Authorization
- 允许的方法：GET, POST, PUT, DELETE, OPTIONS

## 9. 错误处理

### 9.1 错误码定义
```rust
pub enum ApiError {
    BadRequest(String),      // 400
    Unauthorized(String),  // 401
    Forbidden(String),     // 403
    NotFound(String),      // 404
    Conflict(String),      // 409
    InternalServerError,   // 500
}
```

### 9.2 统一响应格式
```json
{
  "success": false,
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "请求参数验证失败",
    "details": {
      "field": "email",
      "message": "邮箱格式不正确"
    }
  }
}
```

## 9. SQLx功能实现示例

### 9.1 CRUD操作示例

#### 查询用户（带分页和搜索）
```rust
use sqlx::{PgPool, Row};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: uuid::Uuid,
    pub email: String,
    pub name: String,
    pub phone: Option<String>,
    pub status: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

pub async fn get_users(
    pool: &PgPool,
    page: i32,
    page_size: i32,
    search: Option<String>,
    status: Option<String>,
) -> Result<(Vec<User>, i64), sqlx::Error> {
    let offset = (page - 1) * page_size;
    
    let mut query = String::from(
        "SELECT id, email, name, phone, status, created_at, updated_at FROM users WHERE 1=1"
    );
    let mut count_query = String::from("SELECT COUNT(*) FROM users WHERE 1=1");
    
    if let Some(search_term) = &search {
        let search_condition = format!(" AND (email ILIKE '%{}%' OR name ILIKE '%{}%')", search_term, search_term);
        query.push_str(&search_condition);
        count_query.push_str(&search_condition);
    }
    
    if let Some(status_term) = &status {
        let status_condition = format!(" AND status = '{}'", status_term);
        query.push_str(&status_condition);
        count_query.push_str(&status_condition);
    }
    
    query.push_str(&format!(" ORDER BY created_at DESC LIMIT {} OFFSET {}", page_size, offset));
    
    let users = sqlx::query_as::<_, User>(&query)
        .fetch_all(pool)
        .await?;
    
    let total: i64 = sqlx::query_scalar(&count_query)
        .fetch_one(pool)
        .await?;
    
    Ok((users, total))
}
```

#### 创建用户（事务处理）
```rust
use sqlx::{PgPool, Transaction, Postgres};
use bcrypt;

pub async fn create_user(
    pool: &PgPool,
    email: &str,
    password: &str,
    name: &str,
    phone: Option<&str>,
) -> Result<uuid::Uuid, sqlx::Error> {
    let mut tx = pool.begin().await?;
    
    // 检查邮箱是否已存在
    let existing: Option<uuid::Uuid> = sqlx::query_scalar(
        "SELECT id FROM users WHERE email = $1"
    )
    .bind(email)
    .fetch_optional(&mut *tx)
    .await?;
    
    if existing.is_some() {
        return Err(sqlx::Error::RowNotFound);
    }
    
    // 哈希密码
    let password_hash = bcrypt::hash(password, 12)
        .map_err(|_| sqlx::Error::Protocol("密码哈希失败".into()))?;
    
    // 插入用户
    let user_id = sqlx::query_scalar::<_, uuid::Uuid>(
        "INSERT INTO users (email, password_hash, name, phone, status) 
         VALUES ($1, $2, $3, $4, 'active') 
         RETURNING id"
    )
    .bind(email)
    .bind(&password_hash)
    .bind(name)
    .bind(phone)
    .fetch_one(&mut *tx)
    .await?;
    
    // 分配默认角色
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) 
         SELECT $1, id FROM roles WHERE name = 'user'"
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    
    tx.commit().await?;
    Ok(user_id)
}
```

#### 更新用户信息
```rust
pub async fn update_user(
    pool: &PgPool,
    user_id: uuid::Uuid,
    name: Option<&str>,
    phone: Option<&str>,
    status: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let mut query = String::from("UPDATE users SET updated_at = NOW()");
    let mut bindings: Vec<String> = Vec::new();
    
    if name.is_some() {
        query.push_str(", name = $1");
        bindings.push("name".to_string());
    }
    if phone.is_some() {
        query.push_str(", phone = $2");
        bindings.push("phone".to_string());
    }
    if status.is_some() {
        query.push_str(", status = $3");
        bindings.push("status".to_string());
    }
    
    query.push_str(" WHERE id = $4");
    
    let result = sqlx::query(&query)
        .bind(name)
        .bind(phone)
        .bind(status)
        .bind(user_id)
        .execute(pool)
        .await?;
    
    Ok(result.rows_affected() > 0)
}
```

### 9.2 SQLx查询构建器

```rust
use sqlx::QueryBuilder;

pub async fn search_users_with_roles(
    pool: &PgPool,
    search_term: &str,
    role_ids: &[uuid::Uuid],
) -> Result<Vec<User>, sqlx::Error> {
    let mut query_builder = QueryBuilder::new(
        "SELECT DISTINCT u.id, u.email, u.name, u.phone, u.status, u.created_at, u.updated_at 
         FROM users u"
    );
    
    if !role_ids.is_empty() {
        query_builder.push(" INNER JOIN user_roles ur ON u.id = ur.user_id");
    }
    
    query_builder.push(" WHERE 1=1");
    
    if !search_term.is_empty() {
        query_builder.push(" AND (u.email ILIKE ")
            .push_bind(format!("%{}%", search_term))
            .push(" OR u.name ILIKE ")
            .push_bind(format!("%{}%", search_term))
            .push(")");
    }
    
    if !role_ids.is_empty() {
        query_builder.push(" AND ur.role_id IN (");
        let mut separated = query_builder.separated(", ");
        for role_id in role_ids {
            separated.push_bind(role_id);
        }
        query_builder.push(")");
    }
    
    query_builder.push(" ORDER BY u.created_at DESC");
    
    let query = query_builder.build_query_as::<User>();
    let users = query.fetch_all(pool).await?;
    
    Ok(users)
}
```

### 9.3 SQLx错误处理

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("数据库错误: {0}")]
    SqlxError(#[from] sqlx::Error),
    
    #[error("数据不存在")]
    NotFound,
    
    #[error("数据已存在")]
    AlreadyExists,
    
    #[error("权限不足")]
    PermissionDenied,
    
    #[error("验证失败: {0}")]
    ValidationError(String),
}

impl From<DatabaseError> for (http::StatusCode, String) {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::SqlxError(sqlx::Error::RowNotFound) => {
                (http::StatusCode::NOT_FOUND, "数据不存在".to_string())
            }
            DatabaseError::SqlxError(sqlx::Error::Database(db_error)) => {
                if db_error.is_unique_violation() {
                    (http::StatusCode::CONFLICT, "数据已存在".to_string())
                } else {
                    (http::StatusCode::INTERNAL_SERVER_ERROR, "数据库错误".to_string())
                }
            }
            DatabaseError::NotFound => (http::StatusCode::NOT_FOUND, "数据不存在".to_string()),
            DatabaseError::AlreadyExists => (http::StatusCode::CONFLICT, "数据已存在".to_string()),
            DatabaseError::PermissionDenied => (http::StatusCode::FORBIDDEN, "权限不足".to_string()),
            DatabaseError::ValidationError(msg) => (http::StatusCode::BAD_REQUEST, msg),
            DatabaseError::SqlxError(_) => (http::StatusCode::INTERNAL_SERVER_ERROR, "数据库错误".to_string()),
        }
    }
}
```

### 9.4 数据库迁移管理（SQLx方案）

```rust
// migrations/001_create_users_table.sql
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    phone VARCHAR(20),
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'suspended')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_status ON users(status);

// 迁移执行器
use sqlx::PgPool;
use std::fs;
use std::path::Path;

pub async fn run_migrations(pool: &PgPool, migrations_dir: &str) -> Result<(), sqlx::Error> {
    let migrations_path = Path::new(migrations_dir);
    
    if !migrations_path.exists() {
        return Err(sqlx::Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "迁移目录不存在"
        )));
    }
    
    let mut entries = fs::read_dir(migrations_path)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path().extension()
                .map_or(false, |ext| ext == "sql")
        })
        .collect::<Vec<_>>();
    
    entries.sort_by_key(|entry| entry.path());
    
    for entry in entries {
        let sql_content = fs::read_to_string(entry.path())?;
        sqlx::query(&sql_content).execute(pool).await?;
        println!("执行迁移: {:?}", entry.file_name());
    }
    
    Ok(())
}
```

## 10. 开发建议

1. **代码组织**：按功能模块组织代码，每个模块包含自己的模型、服务、处理器
2. **错误处理**：统一错误处理，提供清晰的错误信息
3. **日志记录**：使用tracing进行结构化日志记录
4. **测试覆盖**：编写单元测试和集成测试
5. **API文档**：使用swagger或类似工具生成API文档
6. **性能监控**：监控数据库查询性能和API响应时间

### 10.1 SQLx特定建议

1. **查询优化**：使用EXPLAIN分析查询性能，合理使用索引
2. **连接池配置**：根据实际负载调整连接池参数
3. **错误处理**：充分利用SQLx的错误类型进行精确错误处理
4. **事务管理**：合理使用事务，避免长事务
5. **类型安全**：利用SQLx的编译时检查确保SQL正确性
6. **异步编程**：充分利用SQLx的异步特性提高并发性能

## 11. 部署准备

1. **环境变量**：确保所有敏感信息通过环境变量配置
2. **数据库迁移**：在部署前执行数据库迁移
3. **健康检查**：实现健康检查端点
4. **监控告警**：配置日志监控和告警
5. **备份策略**：制定数据库备份和恢复策略

### 11.1 SQLx部署注意事项

1. **编译时检查**：确保部署环境有数据库连接，以便编译时验证SQL
2. **迁移管理**：建立完善的迁移管理机制
3. **连接池监控**：监控连接池状态和性能指标
4. **慢查询监控**：监控和优化慢查询
5. **数据库权限**：使用最小权限原则配置数据库用户

## 12. 日志配置

使用tracing进行结构化日志记录：
- 请求日志：记录请求方法、路径、状态码、响应时间
- 错误日志：记录错误详情和堆栈信息
- 审计日志：记录用户的重要操作
- 性能日志：记录慢查询和性能瓶颈

### 12.1 SQLx查询日志
```rust
use tracing::{info, instrument};

#[instrument(skip(pool))]
pub async fn get_user_by_id(pool: &PgPool, user_id: uuid::Uuid) -> Result<User, sqlx::Error> {
    info!("查询用户信息: user_id={}", user_id);
    
    let start = std::time::Instant::now();
    
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, name, phone, status, created_at, updated_at FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    
    let duration = start.elapsed();
    info!("查询完成: user_id={}, 耗时={:?}", user_id, duration);
    
    user.ok_or(sqlx::Error::RowNotFound)
}
```