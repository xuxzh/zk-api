use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 统一的API响应格式
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// 分页信息
#[derive(Debug, Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub page_size: i64,
    pub total: i64,
    pub total_pages: i64,
    pub has_next: bool,
    pub has_previous: bool,
}

/// 分页响应格式
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub success: bool,
    pub data: Vec<T>,
    pub pagination: Pagination,
    pub message: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl<T> ApiResponse<T>
where
    T: Serialize,
{
    /// 创建成功响应
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
            timestamp: Utc::now(),
        }
    }

    /// 创建成功响应并带消息
    pub fn success_with_message(data: T, message: String) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: Some(message),
            timestamp: Utc::now(),
        }
    }
}

impl ApiResponse<()> {
    /// 创建空的成功响应
    pub fn success_empty() -> Self {
        Self {
            success: true,
            data: Some(()),
            message: None,
            timestamp: Utc::now(),
        }
    }

    /// 创建空的成功响应并带消息
    pub fn success_empty_with_message(message: String) -> Self {
        Self {
            success: true,
            data: Some(()),
            message: Some(message),
            timestamp: Utc::now(),
        }
    }
}

impl<T> PaginatedResponse<T>
where
    T: Serialize,
{
    /// 创建分页响应
    pub fn new(
        data: Vec<T>,
        page: i64,
        page_size: i64,
        total: i64,
    ) -> Self {
        let total_pages = (total + page_size - 1) / page_size;
        let has_next = page < total_pages;
        let has_previous = page > 1;
        
        Self {
            success: true,
            data,
            pagination: Pagination {
                page,
                page_size,
                total,
                total_pages,
                has_next,
                has_previous,
            },
            message: None,
            timestamp: Utc::now(),
        }
    }

    /// 创建分页响应并带消息
    pub fn new_with_message(
        data: Vec<T>,
        page: i64,
        page_size: i64,
        total: i64,
        message: String,
    ) -> Self {
        let total_pages = (total + page_size - 1) / page_size;
        let has_next = page < total_pages;
        let has_previous = page > 1;
        
        Self {
            success: true,
            data,
            pagination: Pagination {
                page,
                page_size,
                total,
                total_pages,
                has_next,
                has_previous,
            },
            message: Some(message),
            timestamp: Utc::now(),
        }
    }
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

impl<T> IntoResponse for PaginatedResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

/// 便捷的响应创建宏
#[macro_export]
macro_rules! ok_response {
    ($data:expr) => {
        Ok($crate::response::ApiResponse::success($data))
    };
    ($data:expr, $message:expr) => {
        Ok($crate::response::ApiResponse::success_with_message($data, $message.to_string()))
    };
}

#[macro_export]
macro_rules! ok_empty {
    () => {
        Ok($crate::response::ApiResponse::success_empty())
    };
    ($message:expr) => {
        Ok($crate::response::ApiResponse::success_empty_with_message($message.to_string()))
    };
}

#[macro_export]
macro_rules! ok_paginated {
    ($data:expr, $page:expr, $page_size:expr, $total:expr) => {
        Ok($crate::response::PaginatedResponse::new($data, $page, $page_size, $total))
    };
    ($data:expr, $page:expr, $page_size:expr, $total:expr, $message:expr) => {
        Ok($crate::response::PaginatedResponse::new_with_message($data, $page, $page_size, $total, $message.to_string()))
    };
}