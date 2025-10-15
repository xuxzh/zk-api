#!/bin/bash

# API测试脚本
BASE_URL="http://localhost:3000"

echo "=== 测试Axum RBAC后端API ==="

# 健康检查
echo "1. 测试健康检查..."
curl -s "$BASE_URL/health"
echo -e "\n"

# 注册用户
echo "2. 注册用户..."
REGISTER_RESPONSE=$(curl -s -X POST "$BASE_URL/api/auth/register" \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testuser",
    "email": "test@example.com",
    "password": "password123",
    "full_name": "Test User"
  }')
echo "$REGISTER_RESPONSE"
echo -e "\n"

# 用户登录
echo "3. 用户登录..."
LOGIN_RESPONSE=$(curl -s -X POST "$BASE_URL/api/auth/login" \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }')
echo "$LOGIN_RESPONSE"
echo -e "\n"

# 获取用户列表
echo "4. 获取用户列表..."
curl -s -X GET "$BASE_URL/api/users"
echo -e "\n"

echo "=== API测试完成 ==="