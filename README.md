# Axum RBAC 后端项目

基于Rust和Axum框架的RBAC（基于角色的访问控制）后端系统，支持两种数据库访问方案：Diesel ORM和SQLx直连。

## 项目特性

- ✅ 基于Axum的RESTful API
- ✅ JWT认证和授权
- ✅ RBAC权限管理系统
- ✅ 用户管理（CRUD操作）
- ✅ 角色和权限管理
- ✅ 数据库迁移系统
- ✅ 错误处理和日志记录
- ✅ 输入验证

## 技术栈

- **Web框架**: Axum
- **数据库**: PostgreSQL
- **ORM**: Diesel (当前使用)
- **认证**: JWT (jsonwebtoken)
- **密码哈希**: bcrypt
- **异步运行时**: Tokio
- **序列化**: Serde
- **配置**: config crate
- **日志**: tracing

## 项目结构

```
zk-api/
├── src/
│   ├── main.rs              # 应用入口点
│   ├── config.rs            # 配置管理
│   ├── error.rs             # 错误处理
│   ├── db/
│   │   └── mod.rs           # 数据库连接配置
│   ├── models/
│   │   └── mod.rs           # 数据模型定义
│   ├── services/
│   │   ├── mod.rs           # 服务模块导出
│   │   └── user_service.rs  # 用户服务
│   ├── handlers/
│   │   ├── mod.rs           # 处理器模块导出
│   │   ├── auth_handler.rs  # 认证处理器
│   │   └── user_handler.rs  # 用户处理器
│   ├── routes.rs            # 路由配置
│   └── schema.rs            # 数据库模式（自动生成）
├── migrations/              # 数据库迁移文件
│   └── 2024-01-01-000001_initial_schema/
│       ├── up.sql            # 升级脚本
│       └── down.sql          # 回滚脚本
├── diesel.toml              # Diesel配置
├── Cargo.toml               # Rust依赖配置
└── README.md               # 项目文档
```

## API端点

### 认证相关
- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录

### 用户管理
- `POST /api/users` - 创建用户
- `GET /api/users` - 获取用户列表
- `GET /api/users/:user_id` - 获取单个用户
- `PUT /api/users/:user_id` - 更新用户信息
- `DELETE /api/users/:user_id` - 删除用户

### 系统
- `GET /health` - 健康检查

## 环境要求

1. **Rust**: 1.70+
2. **PostgreSQL**: 12+
3. **libpq**: PostgreSQL客户端库

## 安装和运行

### 1. 安装PostgreSQL

在macOS上：
```bash
brew install postgresql
brew services start postgresql
```

在Ubuntu/Debian上：
```bash
sudo apt-get update
sudo apt-get install postgresql postgresql-contrib libpq-dev
```

### 2. 创建数据库

```bash
# 连接到PostgreSQL
psql -U postgres

# 创建数据库和用户
CREATE DATABASE axum_rbac_db;
CREATE USER axum_user WITH PASSWORD 'your_password';
GRANT ALL PRIVILEGES ON DATABASE axum_rbac_db TO axum_user;
\q
```

### 3. 配置环境变量

创建 `.env` 文件：
```bash
DATABASE_URL=postgres://axum_user:your_password@localhost/axum_rbac_db
JWT_SECRET=your_jwt_secret_key_here
JWT_EXPIRATION=86400
SERVER_HOST=127.0.0.1
SERVER_PORT=3000
```

### 4. 运行数据库迁移

```bash
# 安装Diesel CLI工具
cargo install diesel_cli --no-default-features --features postgres

# 运行迁移
diesel migration run
```

### 5. 运行应用

```bash
cargo run
```

应用将在 `http://127.0.0.1:3000` 启动。

## 测试API

### 注册用户
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "admin",
    "email": "admin@example.com",
    "password": "password123",
    "full_name": "Administrator"
  }'
```

### 用户登录
```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "admin@example.com",
    "password": "password123"
  }'
```

### 获取用户列表
```bash
curl -X GET http://localhost:3000/api/users
```

## 开发说明

### 数据库模式修改

1. 修改 `src/models/mod.rs` 中的模型定义
2. 创建新的迁移：
   ```bash
   diesel migration generate your_migration_name
   ```
3. 编辑生成的迁移文件
4. 运行迁移：
   ```bash
   diesel migration run
   ```

### 切换到SQLx方案

项目已预留SQLx支持，如需切换：

1. 在 `Cargo.toml` 中取消SQLx依赖的注释
2. 创建 `src/db/sqlx.rs` 文件
3. 修改 `src/main.rs` 使用SQLx连接

## 错误码说明

- `400` - 请求参数错误
- `401` - 未认证
- `403` - 无权限
- `404` - 资源不存在
- `409` - 资源冲突
- `422` - 验证错误
- `500` - 服务器内部错误

## 安全考虑

- 密码使用bcrypt哈希存储
- JWT令牌有过期时间
- 输入参数经过验证
- 数据库查询使用参数化查询

## 许可证

MIT License