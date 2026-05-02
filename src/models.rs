use serde::{Deserialize, Serialize};

#[derive(Serialize, sqlx::FromRow)] // FromRow = teach sqlx to map DB row → struct
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
}

// Request / Response

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Serialize)]
pub struct CustomUserResponse {
    pub users: Vec<User>,
    pub page: u32,
    pub limit: u32,
}

#[derive(Serialize)]
pub struct DeleteResponse {
    pub message: String,
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub name: String,
    pub email: String,
    pub password: String
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

// NOT derived with Serialize — never expose this in responses
#[derive(sqlx::FromRow)]
pub struct AuthUser {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub password_hash: String,
}
