# Shopping Mall API - Rust Edition

A complete e-commerce REST API built with Rust, Axum, and SeaORM.

## 🚀 Tech Stack

- **Framework**: Axum 0.7 (High-performance async web framework)
- **ORM**: SeaORM 0.12 (Type-safe async ORM)
- **Database**: SQLite (Development) - easily switchable to PostgreSQL/MySQL
- **Authentication**: JWT (JSON Web Tokens)
- **Password Hashing**: bcrypt
- **Validation**: validator
- **Logging**: tracing & tracing-subscriber

## 📋 Features

- ✅ JWT-based authentication and authorization
- ✅ RESTful API design
- ✅ Complete CRUD operations for all entities
- ✅ Transaction management for orders
- ✅ Stock management with validation
- ✅ Cart to order workflow
- ✅ Order cancellation with stock restoration
- ✅ Price snapshot in orders
- ✅ Comprehensive error handling
- ✅ Request validation
- ✅ CORS support
- ✅ Logging and tracing

## 🗄️ Database Schema

- **users**: User accounts with authentication
- **categories**: Product categories
- **products**: Product catalog with stock management
- **cart**: Shopping cart items
- **orders**: Order records with status tracking
- **order_items**: Order line items with price snapshots

## 🛠️ Installation

### Prerequisites

- Rust 1.70+ (install from https://rustup.rs/)
- Cargo (comes with Rust)

### Quick Start

1. **Clone the repository**
```bash
cd shopping-mall-rust
```

2. **Install dependencies**
```bash
cargo build
```

3. **Set up environment variables** (optional)
```bash
# .env file is already configured with defaults
# You can modify it if needed
```

4. **Run the application**
```bash
cargo run
```

The server will start on `http://localhost:3000`

## 📚 API Endpoints

### Authentication (No auth required)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/auth/register` | Register a new user |
| POST | `/auth/login` | Login and get JWT token |

### Users (🔒 Auth required)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/users` | Get all users |
| GET | `/users/me` | Get current user profile |
| GET | `/users/:id` | Get user by ID |
| PUT | `/users/:id` | Update user |
| DELETE | `/users/:id` | Delete user |

### Categories (Public)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/categories` | Create category |
| GET | `/categories` | Get all categories |
| GET | `/categories/:id` | Get category by ID |
| PUT | `/categories/:id` | Update category |
| DELETE | `/categories/:id` | Delete category |

### Products (Public)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products` | Create product |
| GET | `/products` | Get all products |
| GET | `/products?categoryId=1` | Filter by category |
| GET | `/products/:id` | Get product by ID |
| PUT | `/products/:id` | Update product |
| DELETE | `/products/:id` | Delete product |

### Cart (🔒 Auth required)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/cart` | Add item to cart |
| GET | `/cart` | Get my cart |
| PUT | `/cart/:id` | Update cart item quantity |
| DELETE | `/cart/:id` | Remove item from cart |
| DELETE | `/cart` | Clear entire cart |

### Orders (🔒 Auth required)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders/from-cart` | Create order from cart |
| GET | `/orders` | Get all orders |
| GET | `/orders/my-orders` | Get my orders |
| GET | `/orders/:id` | Get order by ID |
| PUT | `/orders/:id/status` | Update order status |
| PUT | `/orders/:id/cancel` | Cancel order |

## 🧪 Testing

### Manual Testing with cURL

#### 1. Register a user
```bash
curl -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123",
    "name": "Test User",
    "phone": "010-1234-5678",
    "address": "Seoul, Korea"
  }'
```

#### 2. Login
```bash
curl -X POST http://localhost:3000/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }'
```

Save the `access_token` from the response.

#### 3. Create a category
```bash
curl -X POST http://localhost:3000/categories \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Electronics",
    "description": "Electronic devices and accessories"
  }'
```

#### 4. Create a product
```bash
curl -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -d '{
    "name": "iPhone 15 Pro",
    "description": "Latest iPhone model",
    "price": 1500000,
    "stock": 50,
    "categoryId": 1,
    "imageUrl": "https://example.com/iphone.jpg"
  }'
```

#### 5. Add to cart (with authentication)
```bash
curl -X POST http://localhost:3000/cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  -d '{
    "productId": 1,
    "quantity": 2
  }'
```

#### 6. View cart
```bash
curl -X GET http://localhost:3000/cart \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

#### 7. Create order from cart
```bash
curl -X POST http://localhost:3000/orders/from-cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  -d '{
    "shippingAddress": "Seoul, Gangnam-gu"
  }'
```

#### 8. View my orders
```bash
curl -X GET http://localhost:3000/orders/my-orders \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

#### 9. Cancel an order
```bash
curl -X PUT http://localhost:3000/orders/1/cancel \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

## 🔧 Configuration

### Environment Variables

Create a `.env` file in the project root:

```env
DATABASE_URL=sqlite://shopping_mall.db?mode=rwc
PORT=3000
JWT_SECRET=your-secret-key-change-in-production
RUST_LOG=shopping_mall_axum_api=debug,tower_http=debug
```

### Database

The application uses SQLite by default. To switch to PostgreSQL:

1. Update `Cargo.toml`:
```toml
sea-orm = { version = "0.12", features = ["sqlx-postgres", "runtime-tokio-native-tls", "macros"] }
```

2. Update `DATABASE_URL` in `.env`:
```
DATABASE_URL=postgres://user:password@localhost/shopping_mall
```

## 📁 Project Structure

```
src/
├── main.rs              # Application entry point
├── dto/                 # Data Transfer Objects
│   ├── auth.rs         # Auth DTOs
│   ├── user.rs         # User DTOs
│   ├── category.rs     # Category DTOs
│   ├── product.rs      # Product DTOs
│   ├── cart.rs         # Cart & Order DTOs
│   └── mod.rs
├── handlers/            # Request handlers (controllers)
│   ├── auth.rs
│   ├── user.rs
│   ├── category.rs
│   ├── product.rs
│   ├── cart.rs
│   ├── order.rs
│   └── mod.rs
├── middleware/          # Middleware components
│   ├── auth.rs         # JWT authentication
│   └── mod.rs
├── models/              # Database entities
│   ├── user.rs
│   ├── category.rs
│   ├── product.rs
│   ├── cart.rs
│   ├── order.rs
│   ├── order_item.rs
│   └── mod.rs
├── routes/              # Route definitions
│   └── mod.rs
└── utils/               # Utility functions
    ├── jwt.rs          # JWT token handling
    ├── password.rs     # Password hashing
    └── mod.rs
```

## 🔐 Security Features

- **Password Hashing**: bcrypt with cost factor 10
- **JWT Authentication**: 24-hour token expiration
- **Input Validation**: Comprehensive request validation
- **SQL Injection Prevention**: ORM-based queries
- **CORS**: Configured for cross-origin requests

## 🎯 Business Logic

### Stock Management
- Stock is validated when adding to cart
- Stock is deducted when order is created
- Stock is restored when order is cancelled
- Cannot cancel shipped/delivered orders

### Price Snapshot
- Order items save the price at time of purchase
- Future price changes don't affect past orders

### Order Status Flow
```
pending → paid → shipped → delivered
   ↓        ↓
cancelled  cancelled
```

### Transaction Safety
- Order creation is atomic (all-or-nothing)
- Stock updates are transactional
- Cart is cleared only after successful order

## 🚀 Performance

- **Async/Await**: Non-blocking I/O operations
- **Connection Pooling**: Database connection pool
- **Efficient Queries**: Optimized with SeaORM
- **Type Safety**: Compile-time checks prevent runtime errors

## 📝 Development

### Run in development mode
```bash
cargo run
```

### Run with debug logging
```bash
RUST_LOG=debug cargo run
```

### Build for production
```bash
cargo build --release
./target/release/shopping_mall_axum_api
```

### Format code
```bash
cargo fmt
```

### Run linter
```bash
cargo clippy
```

## 🐛 Troubleshooting

### Database locked error
SQLite can handle multiple readers but only one writer. If you get a "database is locked" error, ensure you're not running multiple instances.

### Port already in use
Change the `PORT` in `.env` file or kill the process using port 3000:
```bash
# Windows
netstat -ano | findstr :3000
taskkill /PID <PID> /F

# Linux/Mac
lsof -ti:3000 | xargs kill -9
```

## 📄 License

MIT License - feel free to use this project for learning or commercial purposes.

## 🤝 Contributing

This is a learning project. Feel free to fork and modify!

## 📮 Contact

For questions or feedback, please open an issue on the repository.

---

**Built with ❤️ using Rust and Axum**
