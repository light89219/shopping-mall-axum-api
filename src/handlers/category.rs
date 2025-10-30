use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use validator::Validate;

use crate::{
    dto::{CategoryResponse, CreateCategoryRequest, MessageResponse, UpdateCategoryRequest, CategoryProductInfo},
    models::{category, product},
};

pub async fn create_category(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), (StatusCode, Json<serde_json::Value>)> {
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

    // Check if category name already exists
    let existing = category::Entity::find()
        .filter(category::Column::Name.eq(&payload.name))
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
        })?;

    if existing.is_some() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": "Category name already exists"
            })),
        ));
    }

    let new_category = category::ActiveModel {
        name: Set(payload.name),
        description: Set(payload.description),
        created_at: Set(chrono::Utc::now()),
        updated_at: Set(chrono::Utc::now()),
        ..Default::default()
    };

    let category = new_category.insert(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to create category: {}", e)
            })),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(CategoryResponse {
            id: category.id,
            name: category.name,
            description: category.description,
            products: None,
            created_at: category.created_at.to_rfc3339(),
            updated_at: category.updated_at.to_rfc3339(),
        }),
    ))
}

pub async fn get_all_categories(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<CategoryResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let categories = category::Entity::find().all(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Database error: {}", e)
            })),
        )
    })?;

    let mut responses = Vec::new();
    for cat in categories {
        let products = product::Entity::find()
            .filter(product::Column::CategoryId.eq(cat.id))
            .all(&db)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "statusCode": 500,
                        "message": format!("Database error: {}", e)
                    })),
                )
            })?;

        let product_infos: Vec<CategoryProductInfo> = products
            .into_iter()
            .map(|p| CategoryProductInfo {
                id: p.id,
                name: p.name,
                price: p.price.to_string(),
                stock: p.stock,
            })
            .collect();

        responses.push(CategoryResponse {
            id: cat.id,
            name: cat.name,
            description: cat.description,
            products: Some(product_infos),
            created_at: cat.created_at.to_rfc3339(),
            updated_at: cat.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(responses))
}

pub async fn get_category_by_id(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<CategoryResponse>, (StatusCode, Json<serde_json::Value>)> {
    let category = category::Entity::find_by_id(id)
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
                    "message": format!("Category with ID {} not found", id)
                })),
            )
        })?;

    let products = product::Entity::find()
        .filter(product::Column::CategoryId.eq(category.id))
        .all(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Database error: {}", e)
                })),
            )
        })?;

    let product_infos: Vec<CategoryProductInfo> = products
        .into_iter()
        .map(|p| CategoryProductInfo {
            id: p.id,
            name: p.name,
            price: p.price.to_string(),
            stock: p.stock,
        })
        .collect();

    Ok(Json(CategoryResponse {
        id: category.id,
        name: category.name,
        description: category.description,
        products: Some(product_infos),
        created_at: category.created_at.to_rfc3339(),
        updated_at: category.updated_at.to_rfc3339(),
    }))
}

pub async fn update_category(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, (StatusCode, Json<serde_json::Value>)> {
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

    let category = category::Entity::find_by_id(id)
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
                    "message": format!("Category with ID {} not found", id)
                })),
            )
        })?;

    let mut active_model: category::ActiveModel = category.into();

    if let Some(name) = payload.name {
        active_model.name = Set(name);
    }
    if let Some(description) = payload.description {
        active_model.description = Set(Some(description));
    }

    active_model.updated_at = Set(chrono::Utc::now());

    let updated = active_model.update(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update category: {}", e)
            })),
        )
    })?;

    Ok(Json(CategoryResponse {
        id: updated.id,
        name: updated.name,
        description: updated.description,
        products: None,
        created_at: updated.created_at.to_rfc3339(),
        updated_at: updated.updated_at.to_rfc3339(),
    }))
}

pub async fn delete_category(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<serde_json::Value>)> {
    let category = category::Entity::find_by_id(id)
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
                    "message": format!("Category with ID {} not found", id)
                })),
            )
        })?;

    category::Entity::delete_by_id(category.id)
        .exec(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to delete category: {}", e)
                })),
            )
        })?;

    Ok(Json(MessageResponse {
        message: "Category deleted successfully".to_string(),
    }))
}