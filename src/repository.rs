use crate::errors::AppError;
use crate::models::{AuthUser, User};
use sqlx::PgPool;

#[derive(Clone)]
pub struct UserRepository {
    db: PgPool,
}

impl UserRepository {
    pub fn new(db: PgPool) -> Self {
        UserRepository { db }
    }

    pub async fn find_all(&self, limit: i64, offset: i64) -> Result<Vec<User>, AppError> {
        sqlx::query_as!(
            User,
            "SELECT id, name, email FROM users LIMIT $1 OFFSET $2",
            limit,
            offset
            ).fetch_all(&self.db)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<User>, AppError> {
        sqlx::query_as!(User, "SELECT id, name, email FROM users WHERE id = $1", id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<AuthUser>, AppError> {
        sqlx::query_as!(
            AuthUser,
            "SELECT id, name, email, password_hash FROM users WHERE email = $1",
            email
        )
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))
    }

    pub async fn create(&self, name: String, email: String, password_hash: String) -> Result<User, AppError> {
        sqlx::query_as!(
            User,
            "INSERT INTO users (name, email, password_hash) VALUES ($1, $2, $3)
             RETURNING id, name, email",
            name,
            email,
            password_hash
        )
        .fetch_one(&self.db)
        .await
        .map_err(|e| {
            if e.to_string().contains("23505") {
                AppError::BadRequest(format!("Email '{email}' already taken"))
            } else {
                AppError::InternalServerError(e.to_string())
            }
        })
    }

    pub async fn delete(&self, id: i32) -> Result<bool, AppError> {
        let result = sqlx::query!("DELETE FROM users WHERE id = $1 RETURNING id", id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;

        Ok(result.is_some()) // true = deleted, false = not found
    }

    pub async fn update(
        &self,
        id: i32,
        name: String,
        email: String,
    ) -> Result<Option<User>, AppError> {
        sqlx::query_as!(
            User,
            "UPDATE users SET name = $1, email = $2
             WHERE id = $3
             RETURNING id, name, email",
            name,
            email,
            id
        )
        .fetch_optional(&self.db) // None means no row with that id existed
        .await
        .map_err(|e| AppError::InternalServerError(e.to_string()))
    }
}
