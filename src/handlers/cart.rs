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
    dto::{AddToCartRequest, CartProductInfo, CartResponse, Claims, MessageResponse, ProductCategoryInfo, UpdateCartRequest},
    models::{cart, category, product},
};

pub async fn add_to_cart(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<AddToCartRequest>,
) -> Result<(StatusCode, Json<CartResponse>), (StatusCode, Json<serde_json::Value>)> {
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

    // Verify product exists and check stock
    let product = product::Entity::find_by_id(payload.product_id)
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
                    "message": format!("Product with ID {} not found", payload.product_id)
                })),
            )
        })?;

    if product.stock < payload.quantity {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": "Not enough stock available"
            })),
        ));
    }

    // Check if item already in cart
    let existing = cart::Entity::find()
        .filter(cart::Column::UserId.eq(claims.sub))
        .filter(cart::Column::ProductId.eq(payload.product_id))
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

    let cart_item = if let Some(existing_item) = existing {
        let new_quantity = existing_item.quantity + payload.quantity;
        if product.stock < new_quantity {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": "Not enough stock available"
                })),
            ));
        }

        let mut active: cart::ActiveModel = existing_item.into();
        active.quantity = Set(new_quantity);
        active.updated_at = Set(chrono::Utc::now());
        active.update(&db).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to update cart: {}", e)
                })),
            )
        })?
    } else {
        let new_cart = cart::ActiveModel {
            user_id: Set(claims.sub),
            product_id: Set(payload.product_id),
            quantity: Set(payload.quantity),
            created_at: Set(chrono::Utc::now()),
            updated_at: Set(chrono::Utc::now()),
            ..Default::default()
        };

        new_cart.insert(&db).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to add to cart: {}", e)
                })),
            )
        })?
    };

    Ok((
        StatusCode::CREATED,
        Json(CartResponse {
            id: cart_item.id,
            user_id: cart_item.user_id,
            product_id: cart_item.product_id,
            product: None,
            quantity: cart_item.quantity,
            created_at: cart_item.created_at.to_rfc3339(),
            updated_at: cart_item.updated_at.to_rfc3339(),
        }),
    ))
}

pub async fn get_cart(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<CartResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let cart_items = cart::Entity::find()
        .filter(cart::Column::UserId.eq(claims.sub))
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

    let mut responses = Vec::new();
    for item in cart_items {
        let prod = product::Entity::find_by_id(item.product_id)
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

        let product_info = if let Some(p) = prod {
            let cat = category::Entity::find_by_id(p.category_id)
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

            Some(CartProductInfo {
                id: p.id,
                name: p.name,
                price: p.price.to_string(),
                stock: p.stock,
                image_url: p.image_url,
                category: cat.map(|c| ProductCategoryInfo {
                    id: c.id,
                    name: c.name,
                }),
            })
        } else {
            None
        };

        responses.push(CartResponse {
            id: item.id,
            user_id: item.user_id,
            product_id: item.product_id,
            product: product_info,
            quantity: item.quantity,
            created_at: item.created_at.to_rfc3339(),
            updated_at: item.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(responses))
}

pub async fn update_cart(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateCartRequest>,
) -> Result<Json<CartResponse>, (StatusCode, Json<serde_json::Value>)> {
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

    let cart_item = cart::Entity::find_by_id(id)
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
                    "message": format!("Cart item with ID {} not found", id)
                })),
            )
        })?;

    if cart_item.user_id != claims.sub {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "statusCode": 403,
                "message": "You can only update your own cart items"
            })),
        ));
    }

    // Check stock
    let product = product::Entity::find_by_id(cart_item.product_id)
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
                    "message": "Product not found"
                })),
            )
        })?;

    if product.stock < payload.quantity {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": "Not enough stock available"
            })),
        ));
    }

    let mut active: cart::ActiveModel = cart_item.into();
    active.quantity = Set(payload.quantity);
    active.updated_at = Set(chrono::Utc::now());

    let updated = active.update(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update cart: {}", e)
            })),
        )
    })?;

    Ok(Json(CartResponse {
        id: updated.id,
        user_id: updated.user_id,
        product_id: updated.product_id,
        product: None,
        quantity: updated.quantity,
        created_at: updated.created_at.to_rfc3339(),
        updated_at: updated.updated_at.to_rfc3339(),
    }))
}

pub async fn delete_cart_item(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<i32>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<serde_json::Value>)> {
    let cart_item = cart::Entity::find_by_id(id)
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
                    "message": format!("Cart item with ID {} not found", id)
                })),
            )
        })?;

    if cart_item.user_id != claims.sub {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "statusCode": 403,
                "message": "You can only delete your own cart items"
            })),
        ));
    }

    cart::Entity::delete_by_id(id).exec(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to delete cart item: {}", e)
            })),
        )
    })?;

    Ok(Json(MessageResponse {
        message: "Cart item removed successfully".to_string(),
    }))
}

pub async fn clear_cart(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<MessageResponse>, (StatusCode, Json<serde_json::Value>)> {
    cart::Entity::delete_many()
        .filter(cart::Column::UserId.eq(claims.sub))
        .exec(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to clear cart: {}", e)
                })),
            )
        })?;

    Ok(Json(MessageResponse {
        message: "Cart cleared successfully".to_string(),
    }))
}