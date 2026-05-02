use crate::errors::AppError;
use crate::models::{AuthResponse, CustomUserResponse, DeleteResponse, LoginRequest, PaginationParams, RegisterRequest, UpdateUserRequest, User};
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use bcrypt::{hash, verify, DEFAULT_COST};
use tracing::{info, warn, error, debug};
use crate::auth::{generate_token, Claims};

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "UP" }))
}

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>
) -> Result<Json<AuthResponse>, AppError> {
    if body.password.len() < 5 {
        return Err(AppError::BadRequest("Password must be at least 5 charaters".to_string()))
    }

    let password_hash = hash(&body.password, DEFAULT_COST)
        .map_err(|e| AppError::InternalServerError(e.to_string()))?;

    let user = state.repo.create(body.name, body.email, password_hash).await?;

    let token = generate_token(user.id, &user.email, &state.auth_config)?;

    info!(user_id = user.id, "New user registered");

    Ok(Json(AuthResponse { token, user }))
}

pub async fn login(State(state): State<AppState>,
                   Json(body): Json<LoginRequest>
) -> Result<Json<AuthResponse>, AppError> {
    // find user by email
    let auth_user = state.repo.find_by_email(&body.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    // verify password against stored hash
    let is_valid = verify(&body.password, &auth_user.password_hash)
        .map_err(|e| AppError::InternalServerError(e.to_string()))?;

    if !is_valid {
        warn!(email = %body.email, "Failed login attempt");
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let user = User {
        id: auth_user.id,
        name: auth_user.name,
        email: auth_user.email,
    };

    let token = generate_token(user.id, &user.email, &state.auth_config)?;

    info!(user_id = user.id, "User logged in");

    Ok(Json(AuthResponse { token, user }))
}

// Protected route example — Claims extractor does auth automatically
pub async fn get_me(
    claims: Claims,             // ← if JWT is invalid, request is rejected here
    State(state): State<AppState>,
) -> Result<Json<User>, AppError> {
    let user_id: i32 = claims.sub.parse()
        .map_err(|_| AppError::Unauthorized("Invalid token subject".to_string()))?;

    state.repo
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
        .map(Json)
}

pub async fn get_users(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<CustomUserResponse>, AppError> {
    let page = params.page.unwrap_or(1);
    let limit = params.limit.unwrap_or(10);

    if limit > 100 {
        return Err(AppError::BadRequest("Limit cannot exceed 100".to_string()));
    }

    let offset = ((page - 1) * limit) as i64;
    let users = state.repo.find_all(limit as i64, offset).await?;
    info!("Users fetched count: {}", users.len());

    Ok(Json(CustomUserResponse { page, limit, users }))
}

pub async fn get_user(
    _claims: Claims,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<User>, AppError> {
    debug!("Fetching user with ID : {}", id);

    let result = state.repo.find_by_id(id).await;

    match &result {
        Ok(Some(_)) => info!(user_id = id, "User fetched successfully"),
        Ok(None)    => warn!(user_id = id, "User not found"),
        Err(e)  => error!("DB error '{:?}' fetching user with ID : {}", e, id),
    }

    result?
        .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))
        .map(Json)
}

// pub async fn create_user(
//     State(state): State<AppState>,
//     Json(body): Json<CreateUserRequest>,
// ) -> Result<Json<User>, AppError> {
//     if body.name.is_empty() {
//         return Err(AppError::BadRequest("Name cannot be empty".to_string()));
//     }
//     if body.email.is_empty() {
//         return Err(AppError::BadRequest("Email cannot be empty".to_string()));
//     }
//
//     let result = state.repo.create(body.name, body.email).await;
//
//     match &result {
//         Ok(user) => info!("Created user successfully with ID: {}", user.id),
//         Err(e) => error!("Error creating user :: error :: {:?}", e)
//     }
//
//     result.map(Json)
// }

pub async fn delete_user(
    _claims: Claims,
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<DeleteResponse>, AppError> {
    let deleted = state.repo.delete(id).await?;
    if deleted {
        info!("User with ID {} deleted successfully", id);
        Ok(Json(DeleteResponse {
            message: format!("User {id} deleted successfully"),
        }))
    } else {
        error!("Error deleting the User with ID : {}", id);
        Err(AppError::NotFound(format!("User {id} not found")))
    }
}

pub async fn update_user(
    _claims: Claims,
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<Json<User>, AppError> {
    let result = state.repo.update(id, body.name, body.email).await?;
    match result {
        Some(user) => {
            info!("User with ID {} updated successfully", id);
            Ok(Json(user))
        },
        None => {
            error!("Error updating User with ID : {}", id);
            Err(AppError::NotFound(format!("User {id} not found")))
        },
    }
}
