use axum::http::{header, Method};
use sea_orm::{Database, DatabaseConnection};
use std::env;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod dto;
mod handlers;
mod middleware;
mod models;
mod routes;
mod utils;

async fn setup_database() -> Result<DatabaseConnection, anyhow::Error> {
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://shopping_mall.db?mode=rwc".to_string());
    
    tracing::info!("Connecting to database: {}", database_url);
    let db = Database::connect(&database_url).await?;
    
    // Initialize database schema
    initialize_schema(&db).await?;
    
    Ok(db)
}

async fn initialize_schema(db: &DatabaseConnection) -> Result<(), anyhow::Error> {
    use sea_orm::Statement;
    use sea_orm::ConnectionTrait;
    
    let backend = db.get_database_backend();
    
    // Create users table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            email TEXT UNIQUE NOT NULL,
            password TEXT NOT NULL,
            name TEXT NOT NULL,
            phone TEXT,
            address TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#.to_string(),
    )).await?;
    
    // Create categories table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#.to_string(),
    )).await?;
    
    // Create products table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT,
            price TEXT NOT NULL,
            stock INTEGER NOT NULL,
            image_url TEXT,
            category_id INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE CASCADE
        )
        "#.to_string(),
    )).await?;
    
    // Create cart table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS cart (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            product_id INTEGER NOT NULL,
            quantity INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE,
            UNIQUE(user_id, product_id)
        )
        "#.to_string(),
    )).await?;
    
    // Create orders table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS orders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            total_amount TEXT NOT NULL,
            status TEXT NOT NULL,
            shipping_address TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        )
        "#.to_string(),
    )).await?;
    
    // Create order_items table
    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS order_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_id INTEGER NOT NULL,
            product_id INTEGER NOT NULL,
            quantity INTEGER NOT NULL,
            price TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (order_id) REFERENCES orders(id) ON DELETE CASCADE,
            FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE
        )
        "#.to_string(),
    )).await?;
    
    tracing::info!("Database schema initialized successfully");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "shopping_mall_axum_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load .env file if it exists
    dotenvy::dotenv().ok();

    tracing::info!("🚀 Starting Shopping Mall API...");

    // Setup database
    let db = setup_database().await?;
    tracing::info!("✅ Database connected and initialized");

    // Setup CORS
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_origin(Any);

    // Create router
    let app = routes::create_routes(db)
        .layer(ServiceBuilder::new().layer(cors));

    // Get port from environment or use default
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    
    tracing::info!("🌐 Server listening on http://{}", addr);
    tracing::info!("📚 API Documentation:");
    tracing::info!("  - POST   /auth/register");
    tracing::info!("  - POST   /auth/login");
    tracing::info!("  - GET    /users (authenticated)");
    tracing::info!("  - GET    /users/me (authenticated)");
    tracing::info!("  - GET    /categories");
    tracing::info!("  - POST   /categories");
    tracing::info!("  - GET    /products");
    tracing::info!("  - POST   /products");
    tracing::info!("  - GET    /cart (authenticated)");
    tracing::info!("  - POST   /cart (authenticated)");
    tracing::info!("  - POST   /orders/from-cart (authenticated)");
    tracing::info!("  - GET    /orders/my-orders (authenticated)");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}