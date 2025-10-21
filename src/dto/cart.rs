use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct AddToCartRequest {
    pub product_id: i32,
    #[validate(range(min = 1, message = "Quantity must be at least 1"))]
    pub quantity: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCartRequest {
    #[validate(range(min = 1, message = "Quantity must be at least 1"))]
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct CartResponse {
    pub id: i32,
    pub user_id: i32,
    pub product_id: i32,
    pub product: Option<CartProductInfo>,
    pub quantity: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct CartProductInfo {
    pub id: i32,
    pub name: String,
    pub price: String,
    pub stock: i32,
    pub image_url: Option<String>,
    pub category: Option<ProductCategoryInfo>,
}

#[derive(Debug, Serialize)]
pub struct ProductCategoryInfo {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderRequest {
    pub shipping_address: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderDirectRequest {
    pub shipping_address: Option<String>,
    #[validate(length(min = 1, message = "At least one item is required"))]
    pub items: Vec<OrderItemRequest>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct OrderItemRequest {
    pub product_id: i32,
    #[validate(range(min = 1, message = "Quantity must be at least 1"))]
    pub quantity: i32,
    #[validate(range(min = 0.0, message = "Price must be non-negative"))]
    pub price: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: i32,
    pub user_id: i32,
    pub user: Option<OrderUserInfo>,
    pub total_amount: String,
    pub status: String,
    pub shipping_address: Option<String>,
    pub items: Vec<OrderItemResponse>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct OrderUserInfo {
    pub id: i32,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct OrderItemResponse {
    pub id: i32,
    pub order_id: i32,
    pub product_id: i32,
    pub product: Option<OrderItemProductInfo>,
    pub quantity: i32,
    pub price: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct OrderItemProductInfo {
    pub id: i32,
    pub name: String,
    pub image_url: Option<String>,
}