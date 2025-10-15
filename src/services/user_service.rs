use crate::error::{ApiError, ApiResult};
use crate::models::{User, NewUser, UpdateUser};
use crate::db::DbPool;
use diesel::prelude::*;
use uuid::Uuid;
use bcrypt;

pub struct UserService;

impl UserService {
    pub async fn create_user(
        pool: &DbPool,
        username: String,
        email: String,
        password: String,
        full_name: Option<String>,
    ) -> ApiResult<User> {
        let password_hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|_| ApiError::PasswordHashError)?;

        let new_user = NewUser {
            username,
            email,
            password_hash,
            full_name,
            is_active: true,
        };

        let user = pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                diesel::insert_into(crate::schema::users::table)
                    .values(&new_user)
                    .returning(User::as_select())
                    .get_result::<User>(conn)
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        Ok(user)
    }

    pub async fn get_user_by_id(pool: &DbPool, user_id: Uuid) -> ApiResult<User> {
        let user = pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                crate::schema::users::table
                    .find(user_id)
                    .select(User::as_select())
                    .first::<User>(conn)
                    .optional()
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        user.ok_or_else(|| ApiError::NotFound("User not found".to_string()))
    }

    pub async fn get_user_by_email(pool: &DbPool, email: String) -> ApiResult<User> {
        let user = pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                crate::schema::users::table
                    .filter(crate::schema::users::email.eq(email))
                    .select(User::as_select())
                    .first::<User>(conn)
                    .optional()
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        user.ok_or_else(|| ApiError::NotFound("User not found".to_string()))
    }

    pub async fn verify_password(pool: &DbPool, email: String, password: String) -> ApiResult<User> {
        let user = Self::get_user_by_email(pool, email).await?;
        
        let is_valid = bcrypt::verify(password, &user.password_hash)
            .map_err(|_| ApiError::InternalServerError)?;

        if !is_valid {
            return Err(ApiError::Unauthorized("Invalid credentials".to_string()));
        }

        Ok(user)
    }

    pub async fn list_users(pool: &DbPool, limit: i64, offset: i64) -> ApiResult<Vec<User>> {
        let users = pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                crate::schema::users::table
                    .limit(limit)
                    .offset(offset)
                    .select(User::as_select())
                    .load::<User>(conn)
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        Ok(users)
    }

    pub async fn update_user(pool: &DbPool, user_id: Uuid, update_data: UpdateUser) -> ApiResult<User> {
        let user = pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                diesel::update(crate::schema::users::table.find(user_id))
                    .set(&update_data)
                    .returning(User::as_select())
                    .get_result::<User>(conn)
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        Ok(user)
    }

    pub async fn delete_user(pool: &DbPool, user_id: Uuid) -> ApiResult<()> {
        pool.get().await
            .map_err(|_| ApiError::InternalServerError)?
            .interact(move |conn| {
                diesel::delete(crate::schema::users::table.find(user_id))
                    .execute(conn)
            }).await
            .map_err(|_| ApiError::InternalServerError)?
            .map_err(ApiError::DatabaseError)?;

        Ok(())
    }
}