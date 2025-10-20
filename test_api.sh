#!/bin/bash

# API测试脚本
BASE_URL="http://localhost:8080"

echo "=== 测试Axum RBAC后端API ==="

# 健康检查
echo "1. 测试健康检查..."
curl -s "$BASE_URL/health"
echo -e "\n"

# 注册用户
echo "2. 注册用户..."
REGISTER_RESPONSE=$(curl -s -X POST "$BASE_URL/api/v1/auth/register" \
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
LOGIN_RESPONSE=$(curl -s -X POST "$BASE_URL/api/v1/auth/login" \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }')
echo "$LOGIN_RESPONSE"
echo -e "\n"

# 获取用户列表（测试分页）
echo "4. 获取用户列表（第1页，每页5条）..."
curl -s -X GET "$BASE_URL/api/v1/users?page=1&page_size=5"
echo -e "\n"

# 获取用户列表（第2页）
echo "5. 获取用户列表（第2页，每页5条）..."
curl -s -X GET "$BASE_URL/api/v1/users?page=2&page_size=5"
echo -e "\n"

echo "=== API测试完成 ==="