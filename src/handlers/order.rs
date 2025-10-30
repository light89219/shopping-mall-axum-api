use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
    TransactionTrait,
};
use validator::Validate;

use crate::{
    dto::{
        Claims, CreateOrderRequest, MessageResponse, OrderItemProductInfo, OrderItemResponse,
        OrderResponse, OrderUserInfo, UpdateOrderStatusRequest,
    },
    models::{cart, order, order_item, product, user},
};

pub async fn create_order_from_cart(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, Json<serde_json::Value>)> {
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

    // Start transaction
    let txn = db.begin().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Transaction error: {}", e)
            })),
        )
    })?;

    // Get cart items
    let cart_items = cart::Entity::find()
        .filter(cart::Column::UserId.eq(claims.sub))
        .all(&txn)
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

    if cart_items.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": "Cart is empty"
            })),
        ));
    }

    // Check stock and calculate total
    let mut total_amount = 0.0_f64;
    let mut product_data = Vec::new();

    for cart_item in &cart_items {
        let prod = product::Entity::find_by_id(cart_item.product_id)
            .one(&txn)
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
                        "message": format!("Product with ID {} not found", cart_item.product_id)
                    })),
                )
            })?;

        if prod.stock < cart_item.quantity {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": format!("Not enough stock for product: {}", prod.name)
                })),
            ));
        }

        let price: f64 = prod.price.parse().unwrap_or(0.0);
        total_amount += price * cart_item.quantity as f64;
        product_data.push((cart_item.clone(), prod));
    }

    // Create order
    let new_order = order::ActiveModel {
        user_id: Set(claims.sub),
        total_amount: Set(total_amount.to_string()),
        status: Set(order::OrderStatus::Pending),
        shipping_address: Set(payload.shipping_address),
        created_at: Set(chrono::Utc::now()),
        updated_at: Set(chrono::Utc::now()),
        ..Default::default()
    };

    let order_record = new_order.insert(&txn).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to create order: {}", e)
            })),
        )
    })?;

    // Create order items and update stock
    let mut order_items_data = Vec::new();
    for (cart_item, prod) in product_data {
        let new_order_item = order_item::ActiveModel {
            order_id: Set(order_record.id),
            product_id: Set(cart_item.product_id),
            quantity: Set(cart_item.quantity),
            price: Set(prod.price.clone()),
            created_at: Set(chrono::Utc::now()),
            updated_at: Set(chrono::Utc::now()),
            ..Default::default()
        };

        let item = new_order_item.insert(&txn).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to create order item: {}", e)
                })),
            )
        })?;

        // Update stock
        let mut prod_active: product::ActiveModel = prod.clone().into();
        prod_active.stock = Set(prod.stock - cart_item.quantity);
        prod_active.updated_at = Set(chrono::Utc::now());
        prod_active.update(&txn).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to update stock: {}", e)
                })),
            )
        })?;

        order_items_data.push((item, prod.name, prod.image_url));
    }

    // Clear cart
    cart::Entity::delete_many()
        .filter(cart::Column::UserId.eq(claims.sub))
        .exec(&txn)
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

    // Commit transaction
    txn.commit().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Transaction commit failed: {}", e)
            })),
        )
    })?;

    // Get user info
    let user_info = user::Entity::find_by_id(claims.sub)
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
        .map(|u| OrderUserInfo {
            id: u.id,
            email: u.email,
            name: u.name,
        });

    let items: Vec<OrderItemResponse> = order_items_data
        .into_iter()
        .map(|(item, prod_name, prod_image)| OrderItemResponse {
            id: item.id,
            order_id: item.order_id,
            product_id: item.product_id,
            product: Some(OrderItemProductInfo {
                id: item.product_id,
                name: prod_name,
                image_url: prod_image,
            }),
            quantity: item.quantity,
            price: item.price.to_string(),
            created_at: item.created_at.to_rfc3339(),
            updated_at: item.updated_at.to_rfc3339(),
        })
        .collect();

    Ok((
        StatusCode::CREATED,
        Json(OrderResponse {
            id: order_record.id,
            user_id: order_record.user_id,
            user: user_info,
            total_amount: order_record.total_amount.to_string(),
            status: format!("{:?}", order_record.status).to_lowercase(),
            shipping_address: order_record.shipping_address,
            items,
            created_at: order_record.created_at.to_rfc3339(),
            updated_at: order_record.updated_at.to_rfc3339(),
        }),
    ))
}

pub async fn get_all_orders(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<Vec<OrderResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let orders = order::Entity::find().all(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Database error: {}", e)
            })),
        )
    })?;

    let mut responses = Vec::new();
    for ord in orders {
        let items = order_item::Entity::find()
            .filter(order_item::Column::OrderId.eq(ord.id))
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

        let item_responses: Vec<OrderItemResponse> = items
            .into_iter()
            .map(|item| OrderItemResponse {
                id: item.id,
                order_id: item.order_id,
                product_id: item.product_id,
                product: None,
                quantity: item.quantity,
                price: item.price.to_string(),
                created_at: item.created_at.to_rfc3339(),
                updated_at: item.updated_at.to_rfc3339(),
            })
            .collect();

        responses.push(OrderResponse {
            id: ord.id,
            user_id: ord.user_id,
            user: None,
            total_amount: ord.total_amount.to_string(),
            status: format!("{:?}", ord.status).to_lowercase(),
            shipping_address: ord.shipping_address,
            items: item_responses,
            created_at: ord.created_at.to_rfc3339(),
            updated_at: ord.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(responses))
}

pub async fn get_my_orders(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<OrderResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let orders = order::Entity::find()
        .filter(order::Column::UserId.eq(claims.sub))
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
    for ord in orders {
        let items = order_item::Entity::find()
            .filter(order_item::Column::OrderId.eq(ord.id))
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

        let mut item_responses = Vec::new();
        for item in items {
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

            let product_info = prod.map(|p| OrderItemProductInfo {
                id: p.id,
                name: p.name,
                image_url: p.image_url,
            });

            item_responses.push(OrderItemResponse {
                id: item.id,
                order_id: item.order_id,
                product_id: item.product_id,
                product: product_info,
                quantity: item.quantity,
                price: item.price.to_string(),
                created_at: item.created_at.to_rfc3339(),
                updated_at: item.updated_at.to_rfc3339(),
            });
        }

        responses.push(OrderResponse {
            id: ord.id,
            user_id: ord.user_id,
            user: None,
            total_amount: ord.total_amount.to_string(),
            status: format!("{:?}", ord.status).to_lowercase(),
            shipping_address: ord.shipping_address,
            items: item_responses,
            created_at: ord.created_at.to_rfc3339(),
            updated_at: ord.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(responses))
}

pub async fn get_order_by_id(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<i32>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<serde_json::Value>)> {
    let ord = order::Entity::find_by_id(id)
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
                    "message": format!("Order with ID {} not found", id)
                })),
            )
        })?;

    let user_info = user::Entity::find_by_id(ord.user_id)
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
        .map(|u| OrderUserInfo {
            id: u.id,
            email: u.email,
            name: u.name,
        });

    let items = order_item::Entity::find()
        .filter(order_item::Column::OrderId.eq(ord.id))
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

    let mut item_responses = Vec::new();
    for item in items {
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

        let product_info = prod.map(|p| OrderItemProductInfo {
            id: p.id,
            name: p.name,
            image_url: p.image_url,
        });

        item_responses.push(OrderItemResponse {
            id: item.id,
            order_id: item.order_id,
            product_id: item.product_id,
            product: product_info,
            quantity: item.quantity,
            price: item.price.to_string(),
            created_at: item.created_at.to_rfc3339(),
            updated_at: item.updated_at.to_rfc3339(),
        });
    }

    Ok(Json(OrderResponse {
        id: ord.id,
        user_id: ord.user_id,
        user: user_info,
        total_amount: ord.total_amount.to_string(),
        status: format!("{:?}", ord.status).to_lowercase(),
        shipping_address: ord.shipping_address,
        items: item_responses,
        created_at: ord.created_at.to_rfc3339(),
        updated_at: ord.updated_at.to_rfc3339(),
    }))
}

pub async fn update_order_status(
    State(db): State<DatabaseConnection>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateOrderStatusRequest>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<serde_json::Value>)> {
    let ord = order::Entity::find_by_id(id)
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
                    "message": format!("Order with ID {} not found", id)
                })),
            )
        })?;

    let new_status = match payload.status.to_lowercase().as_str() {
        "pending" => order::OrderStatus::Pending,
        "paid" => order::OrderStatus::Paid,
        "shipped" => order::OrderStatus::Shipped,
        "delivered" => order::OrderStatus::Delivered,
        "cancelled" => order::OrderStatus::Cancelled,
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": "Invalid status value"
                })),
            ))
        }
    };

    let mut active: order::ActiveModel = ord.into();
    active.status = Set(new_status);
    active.updated_at = Set(chrono::Utc::now());

    let updated = active.update(&db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update order: {}", e)
            })),
        )
    })?;

    Ok(Json(OrderResponse {
        id: updated.id,
        user_id: updated.user_id,
        user: None,
        total_amount: updated.total_amount.to_string(),
        status: format!("{:?}", updated.status).to_lowercase(),
        shipping_address: updated.shipping_address,
        items: Vec::new(),
        created_at: updated.created_at.to_rfc3339(),
        updated_at: updated.updated_at.to_rfc3339(),
    }))
}

pub async fn cancel_order(
    State(db): State<DatabaseConnection>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<i32>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<serde_json::Value>)> {
    let ord = order::Entity::find_by_id(id)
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
                    "message": format!("Order with ID {} not found", id)
                })),
            )
        })?;

    if ord.user_id != claims.sub {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "statusCode": 400,
                "message": "You can only cancel your own orders"
            })),
        ));
    }

    match ord.status {
        order::OrderStatus::Shipped | order::OrderStatus::Delivered => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": "Cannot cancel shipped or delivered orders"
                })),
            ))
        }
        order::OrderStatus::Cancelled => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "statusCode": 400,
                    "message": "Order is already cancelled"
                })),
            ))
        }
        _ => {}
    }

    // Start transaction
    let txn = db.begin().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Transaction error: {}", e)
            })),
        )
    })?;

    // Get order items
    let items = order_item::Entity::find()
        .filter(order_item::Column::OrderId.eq(ord.id))
        .all(&txn)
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

    // Restore stock
    for item in items {
        let prod = product::Entity::find_by_id(item.product_id)
            .one(&txn)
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
                        "message": format!("Product with ID {} not found", item.product_id)
                    })),
                )
            })?;

        let mut prod_active: product::ActiveModel = prod.into();
        prod_active.stock = Set(prod_active.stock.unwrap() + item.quantity);
        prod_active.updated_at = Set(chrono::Utc::now());
        prod_active.update(&txn).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "statusCode": 500,
                    "message": format!("Failed to restore stock: {}", e)
                })),
            )
        })?;
    }

    // Update order status
    let mut active: order::ActiveModel = ord.into();
    active.status = Set(order::OrderStatus::Cancelled);
    active.updated_at = Set(chrono::Utc::now());

    let updated = active.update(&txn).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Failed to update order: {}", e)
            })),
        )
    })?;

    // Commit transaction
    txn.commit().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "statusCode": 500,
                "message": format!("Transaction commit failed: {}", e)
            })),
        )
    })?;

    Ok(Json(OrderResponse {
        id: updated.id,
        user_id: updated.user_id,
        user: None,
        total_amount: updated.total_amount.to_string(),
        status: format!("{:?}", updated.status).to_lowercase(),
        shipping_address: updated.shipping_address,
        items: Vec::new(),
        created_at: updated.created_at.to_rfc3339(),
        updated_at: updated.updated_at.to_rfc3339(),
    }))
}