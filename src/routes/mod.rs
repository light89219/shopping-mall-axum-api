use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};
use sea_orm::DatabaseConnection;

use crate::{
    handlers,
    middleware::auth_middleware,
};

pub fn create_routes(db: DatabaseConnection) -> Router {
    let auth_routes = Router::new()
        .route("/register", post(handlers::register))
        .route("/login", post(handlers::login))
        .with_state(db.clone());

    let user_routes = Router::new()
        .route("/", get(handlers::get_all_users))
        .route("/me", get(handlers::get_me))
        .route("/:id", get(handlers::get_user_by_id))
        .route("/:id", put(handlers::update_user))
        .route("/:id", delete(handlers::delete_user))
        .route_layer(middleware::from_fn(auth_middleware))
        .with_state(db.clone());

    let category_routes = Router::new()
        .route("/", post(handlers::create_category))
        .route("/", get(handlers::get_all_categories))
        .route("/:id", get(handlers::get_category_by_id))
        .route("/:id", put(handlers::update_category))
        .route("/:id", delete(handlers::delete_category))
        .with_state(db.clone());

    let product_routes = Router::new()
        .route("/", post(handlers::create_product))
        .route("/", get(handlers::get_all_products))
        .route("/:id", get(handlers::get_product_by_id))
        .route("/:id", put(handlers::update_product))
        .route("/:id", delete(handlers::delete_product))
        .with_state(db.clone());

    let cart_routes = Router::new()
        .route("/", post(handlers::add_to_cart))
        .route("/", get(handlers::get_cart))
        .route("/", delete(handlers::clear_cart))
        .route("/:id", put(handlers::update_cart))
        .route("/:id", delete(handlers::delete_cart_item))
        .route_layer(middleware::from_fn(auth_middleware))
        .with_state(db.clone());

    let order_routes = Router::new()
        .route("/from-cart", post(handlers::create_order_from_cart))
        .route("/", get(handlers::get_all_orders))
        .route("/my-orders", get(handlers::get_my_orders))
        .route("/:id", get(handlers::get_order_by_id))
        .route("/:id/status", put(handlers::update_order_status))
        .route("/:id/cancel", put(handlers::cancel_order))
        .route_layer(middleware::from_fn(auth_middleware))
        .with_state(db.clone());

    Router::new()
        .nest("/auth", auth_routes)
        .nest("/users", user_routes)
        .nest("/categories", category_routes)
        .nest("/products", product_routes)
        .nest("/cart", cart_routes)
        .nest("/orders", order_routes)
}