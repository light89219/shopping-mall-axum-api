use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use serde::Deserialize;
use validator::Validate;

use crate::{
    dto::{CategoryInfo, CreateProductRequest, MessageResponse, ProductResponse, UpdateProductRequest},
    models::{category, product},
};

#[derive(Debug, Deserialize)]
pub struct ProductQuery {
    #[serde(rename = "categoryId")]
    pub category_id: Option<i32>,
}

pub async fn create_product(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ProductResponse>), (StatusCode, Json<serde_json::Value>)> {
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

    // Verify category exists
    let category_exists = category::Entity::find_by_id(payload.category_id)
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

    if category_exists.is_none() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": format!("Category with ID {} not found", payload.category_id)
            })),
        ));
    }

    let new_product = product::ActiveModel {
        name: Set(payload.name),
        description: Set(payload.description),
        price: Set(payload.price.to_string()),
        stock: Set(payload.stock),
        image_url: Set(payload.image_url),
        category_id: Set(payload.category_id),
        created_at: Set(chrono::Utc::now()),
        updated_at: Set(chrono::Utc::now()),
        ..Default::default()
    };

    let product = new_product.insert(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to create product: {}", e)
            })),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(ProductResponse {
            id: product.id,
            name: product.name,
            description: product.description,
            price: product.price.to_string(),
            stock: product.stock,
            image_url: product.image_url,
            category_id: product.category_id,
            category: None,
            created_at: product.created_at.to_rfc3339(),
            updated_at: product.updated_at.to_rfc3339(),
        }),
    ))
}

pub async fn get_all_products(
    State(db): State<DatabaseConnection>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Vec<ProductResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let mut products_query = product::Entity::find();

    if let Some(category_id) = query.category_id {
        products_query = products_query.filter(product::Column::CategoryId.eq(category_id));
    }

    let products = products_query.all(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Database error: {}", e)
            })),
        )
    })?;

    let mut responses = Vec::new();
    for prod in products {
        let cat = category::Entity::find_by_id(prod.category_id)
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

        let category_info = cat.map(|c| CategoryInfo {
            id: c.id,
            name: c.name,
            description: c.description,
        });

        responses.push(ProductResponse {
            id: prod.id,
            name: prod.name,
            description: prod.description,
            price: prod.price.to_string(),
            stock: prod.stock,
            image_url: prod.image_url,
            category_id: prod.category_id,
            category: category_info,
            created_at: prod.created_at.to_rfc3339(),
            updated_at: prod.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(responses))
}

pub async fn get_product_by_id(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<ProductResponse>, (StatusCode, Json<serde_json::Value>)> {
    let product = product::Entity::find_by_id(id)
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
                    "message": format!("Product with ID {} not found", id)
                })),
            )
        })?;

    let cat = category::Entity::find_by_id(product.category_id)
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

    let category_info = cat.map(|c| CategoryInfo {
        id: c.id,
        name: c.name,
        description: c.description,
    });

    Ok(Json(ProductResponse {
        id: product.id,
        name: product.name,
        description: product.description,
        price: product.price.to_string(),
        stock: product.stock,
        image_url: product.image_url,
        category_id: product.category_id,
        category: category_info,
        created_at: product.created_at.to_rfc3339(),
        updated_at: product.updated_at.to_rfc3339(),
    }))
}

pub async fn update_product(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, (StatusCode, Json<serde_json::Value>)> {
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

    let product = product::Entity::find_by_id(id)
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
                    "message": format!("Product with ID {} not found", id)
                })),
            )
        })?;

    let mut active_model: product::ActiveModel = product.into();

    if let Some(name) = payload.name {
        active_model.name = Set(name);
    }
    if let Some(description) = payload.description {
        active_model.description = Set(Some(description));
    }
    if let Some(price) = payload.price {
        active_model.price = Set(price.to_string());
    }
    if let Some(stock) = payload.stock {
        active_model.stock = Set(stock);
    }
    if let Some(image_url) = payload.image_url {
        active_model.image_url = Set(Some(image_url));
    }
    if let Some(category_id) = payload.category_id {
        // Verify category exists
        let category_exists = category::Entity::find_by_id(category_id)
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

        if category_exists.is_none() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": format!("Category with ID {} not found", category_id)
                })),
            ));
        }
        active_model.category_id = Set(category_id);
    }

    active_model.updated_at = Set(chrono::Utc::now());

    let updated = active_model.update(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update product: {}", e)
            })),
        )
    })?;

    Ok(Json(ProductResponse {
        id: updated.id,
        name: updated.name,
        description: updated.description,
        price: updated.price.to_string(),
        stock: updated.stock,
        image_url: updated.image_url,
        category_id: updated.category_id,
        category: None,
        created_at: updated.created_at.to_rfc3339(),
        updated_at: updated.updated_at.to_rfc3339(),
    }))
}

pub async fn delete_product(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<serde_json::Value>)> {
    let product = product::Entity::find_by_id(id)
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
                    "message": format!("Product with ID {} not found", id)
                })),
            )
        })?;

    product::Entity::delete_by_id(product.id)
        .exec(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to delete product: {}", e)
                })),
            )
        })?;

    Ok(Json(MessageResponse {
        message: "Product deleted successfully".to_string(),
    }))
}