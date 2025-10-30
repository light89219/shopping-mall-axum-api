use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use validator::Validate;

use crate::{
    dto::{Claims, MessageResponse, UpdateUserRequest, UserResponse},
    models::user,
};

pub async fn get_all_users(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<Vec<UserResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let users = user::Entity::find().all(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Database error: {}", e)
            })),
        )
    })?;

    let responses: Vec<UserResponse> = users
        .into_iter()
        .map(|u| UserResponse {
            id: u.id,
            email: u.email,
            name: u.name,
            phone: u.phone,
            address: u.address,
            created_at: u.created_at.to_rfc3339(),
            updated_at: u.updated_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(responses))
}

pub async fn get_me(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<UserResponse>, (StatusCode, Json<serde_json::Value>)> {
    let user = user::Entity::find_by_id(claims.sub)
        .one(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Database error: {}", e)
                })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "statusCode": 404,
                    "message": "User not found"
                })),
            )
        })?;

    Ok(Json(UserResponse {
        id: user.id,
        email: user.email,
        name: user.name,
        phone: user.phone,
        address: user.address,
        created_at: user.created_at.to_rfc3339(),
        updated_at: user.updated_at.to_rfc3339(),
    }))
}

pub async fn get_user_by_id(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<i32>,
) -> Result<Json<UserResponse>, (StatusCode, Json<serde_json::Value>)> {
    let user = user::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Database error: {}", e)
                })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "statusCode": 404,
                    "message": format!("User with ID {} not found", id)
                })),
            )
        })?;

    Ok(Json(UserResponse {
        id: user.id,
        email: user.email,
        name: user.name,
        phone: user.phone,
        address: user.address,
        created_at: user.created_at.to_rfc3339(),
        updated_at: user.updated_at.to_rfc3339(),
    }))
}

pub async fn update_user(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, (StatusCode, Json<serde_json::Value>)> {
    if let Err(e) = payload.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": e.to_string(),
                "error": "Bad Request"
            })),
        ));
    }

    let user = user::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Database error: {}", e)
                })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "statusCode": 404,
                    "message": format!("User with ID {} not found", id)
                })),
            )
        })?;

    let mut active_model: user::ActiveModel = user.into();

    if let Some(name) = payload.name {
        active_model.name = Set(name);
    }
    if let Some(phone) = payload.phone {
        active_model.phone = Set(Some(phone));
    }
    if let Some(address) = payload.address {
        active_model.address = Set(Some(address));
    }

    active_model.updated_at = Set(chrono::Utc::now());

    let updated_user = active_model.update(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update user: {}", e)
            })),
        )
    })?;

    Ok(Json(UserResponse {
        id: updated_user.id,
        email: updated_user.email,
        name: updated_user.name,
        phone: updated_user.phone,
        address: updated_user.address,
        created_at: updated_user.created_at.to_rfc3339(),
        updated_at: updated_user.updated_at.to_rfc3339(),
    }))
}

pub async fn delete_user(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<i32>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<serde_json::Value>)> {
    let user = user::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Database error: {}", e)
                })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "statusCode": 404,
                    "message": format!("User with ID {} not found", id)
                })),
            )
        })?;

    user::Entity::delete_by_id(user.id)
        .exec(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to delete user: {}", e)
                })),
            )
        })?;

    Ok(Json(MessageResponse {
        message: "User deleted successfully".to_string(),
    }))
}