# Quick Start Guide - Shopping Mall Rust API

## 🚀 Get Started in 3 Minutes

### Prerequisites
- Rust 1.70+ (install from https://rustup.rs/)
- cURL or any HTTP client
- Python 3.6+ (optional, for E2E tests)

### Step 1: Run the Server
```bash
cd shopping-mall-rust
cargo run
```

Wait for the server to start. You should see:
```
🚀 Starting Shopping Mall API...
✅ Database connected and initialized
🌐 Server listening on http://0.0.0.0:3000
```

### Step 2: Test the API

Open a new terminal and try these commands:

#### 1. Register a User
```bash
curl -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"user@test.com","password":"pass123","name":"John Doe"}'
```

**Expected Response:**
```json
{
  "access_token": "eyJhbGciOiJIUzI1...",
  "user": {
    "id": 1,
    "email": "user@test.com",
    "name": "John Doe"
  }
}
```

**Save the `access_token` for next steps!**

#### 2. Create a Category
```bash
curl -X POST http://localhost:3000/categories \
  -H "Content-Type: application/json" \
  -d '{"name":"Electronics","description":"Electronic devices"}'
```

#### 3. Create a Product
```bash
curl -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -d '{"name":"iPhone 15","price":1200.50,"stock":50,"category_id":1}'
```

#### 4. Add to Cart (Use your token!)
```bash
curl -X POST http://localhost:3000/cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  -d '{"product_id":1,"quantity":2}'
```

#### 5. View Cart
```bash
curl -X GET http://localhost:3000/cart \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

#### 6. Create Order from Cart
```bash
curl -X POST http://localhost:3000/orders/from-cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  -d '{"shipping_address":"Seoul, Korea"}'
```

#### 7. View My Orders
```bash
curl -X GET http://localhost:3000/orders/my-orders \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

### Step 3: Run E2E Tests (Optional)

The project includes a comprehensive E2E test suite:

```bash
# Make sure the server is running first
python test_api.py
```

**Expected Output:**
```
🧪 Shopping Mall Rust API - E2E Test Suite
============================================================
✓ Test 1: Register User - Status: 201
✓ Test 2: Login - Status: 200
✓ Test 3: Get Current User Profile - Status: 200
...
============================================================
📊 Test Results
============================================================
Passed: 18
Failed: 0
Total:  18
============================================================
🎉 All tests passed!
```

## 📋 Complete Workflow Example

Here's a complete shopping workflow in order:

```bash
# 1. Register
TOKEN=$(curl -s -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"shop@test.com","password":"pass123","name":"Shopper"}' \
  | grep -o '"access_token":"[^"]*' | cut -d'"' -f4)

# 2. Create category
curl -X POST http://localhost:3000/categories \
  -H "Content-Type: application/json" \
  -d '{"name":"Gadgets"}'

# 3. Create product
curl -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -d '{"name":"MacBook Pro","price":2500.00,"stock":10,"category_id":1}'

# 4. Add to cart
curl -X POST http://localhost:3000/cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"product_id":1,"quantity":1}'

# 5. Create order
ORDER_ID=$(curl -s -X POST http://localhost:3000/orders/from-cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"shipping_address":"123 Main St"}' \
  | grep -o '"id":[0-9]*' | head -1 | cut -d':' -f2)

# 6. View order
curl -X GET http://localhost:3000/orders/$ORDER_ID \
  -H "Authorization: Bearer $TOKEN"

# 7. Cancel order
curl -X PUT http://localhost:3000/orders/$ORDER_ID/cancel \
  -H "Authorization: Bearer $TOKEN"
```

## 🎯 Key Features to Test

1. **Stock Management**
   - Try ordering more items than available stock
   - See stock decrease after order
   - See stock restore after cancellation

2. **Authentication**
   - Try accessing `/cart` without token (should fail with 401)
   - Try accessing `/users/me` without token (should fail with 401)

3. **Order Status Flow**
   - Orders start as `pending`
   - Can cancel `pending` or `paid` orders
   - Cannot cancel `shipped` or `delivered` orders

4. **Price Snapshot**
   - Change product price after creating order
   - Check that order still shows original price

## 🐛 Troubleshooting

### Port 3000 already in use
Change the port in `.env`:
```env
PORT=8080
```

### Database errors
Delete the database and restart:
```bash
rm shopping_mall.db*
cargo run
```

### Build errors
Clean and rebuild:
```bash
cargo clean
cargo build
```

## 📚 Next Steps

- Read the full [README.md](README.md) for detailed documentation
- Check [API Endpoints](#api-endpoints) section in README
- Explore the source code in `src/` directory
- Modify and extend the API for your needs

## 💡 Tips

1. **Use a REST client** like Postman or Insomnia for easier testing
2. **Enable debug logging**: Set `RUST_LOG=debug` in `.env`
3. **Check logs** in the terminal where server is running
4. **Database file** is `shopping_mall.db` (can be opened with SQLite browser)

---

**Happy coding! 🦀**