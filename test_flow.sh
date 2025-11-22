#!/bin/bash
set -e

echo "============================================"
echo "🧪 Shopping Mall Rust API - Manual E2E Test"
echo "============================================"
echo ""

# Test 1: Register
echo "✓ Test 1: Register User"
TOKEN=$(curl -s -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"flow@test.com","password":"pass123","name":"Flow Tester"}' \
  | grep -o '"access_token":"[^"]*' | cut -d'"' -f4)
echo "  Token: ${TOKEN:0:40}..."
echo ""

# Test 2: Get Me
echo "✓ Test 2: Get Current User Profile"
curl -s http://localhost:3000/users/me \
  -H "Authorization: Bearer $TOKEN" | head -c 100
echo "..."
echo ""

# Test 3: Create Category
echo "✓ Test 3: Create Category"
curl -s -X POST http://localhost:3000/categories \
  -H "Content-Type: application/json" \
  -d '{"name":"Electronics","description":"Electronic devices"}' | head -c 100
echo "..."
echo ""

# Test 4: Create Product
echo "✓ Test 4: Create Product"
curl -s -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -d '{"name":"iPhone 15 Pro","description":"Latest iPhone","price":1500000.0,"stock":50,"category_id":1,"image_url":"https://example.com/iphone.jpg"}' | head -c 150
echo "..."
echo ""

# Test 5: Get Products
echo "✓ Test 5: Get All Products"
curl -s http://localhost:3000/products | head -c 100
echo "..."
echo ""

# Test 6: Add to Cart
echo "✓ Test 6: Add to Cart (3 items)"
curl -s -X POST http://localhost:3000/cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"product_id":1,"quantity":3}' | head -c 100
echo "..."
echo ""

# Test 7: Get Cart
echo "✓ Test 7: View Cart"
curl -s http://localhost:3000/cart \
  -H "Authorization: Bearer $TOKEN" | head -c 150
echo "..."
echo ""

# Test 8: Create Order
echo "✓ Test 8: Create Order from Cart"
ORDER_RESPONSE=$(curl -s -X POST http://localhost:3000/orders/from-cart \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"shipping_address":"Seoul, Gangnam-gu"}')
echo "$ORDER_RESPONSE" | head -c 200
echo "..."
ORDER_ID=$(echo "$ORDER_RESPONSE" | grep -o '"id":[0-9]*' | head -1 | cut -d':' -f2)
echo "  Order ID: $ORDER_ID"
echo ""

# Test 9: Verify Cart Empty
echo "✓ Test 9: Verify Cart is Empty"
CART=$(curl -s http://localhost:3000/cart -H "Authorization: Bearer $TOKEN")
if [ "$CART" == "[]" ]; then
  echo "  ✅ Cart is empty (as expected)"
else
  echo "  ❌ Cart should be empty but isn't"
fi
echo ""

# Test 10: Verify Stock Deducted
echo "✓ Test 10: Verify Stock Deducted"
PRODUCT=$(curl -s http://localhost:3000/products/1)
STOCK=$(echo "$PRODUCT" | grep -o '"stock":[0-9]*' | cut -d':' -f2)
echo "  Current stock: $STOCK (should be 47 = 50 - 3)"
echo ""

# Test 11: Get My Orders
echo "✓ Test 11: Get My Orders"
curl -s http://localhost:3000/orders/my-orders \
  -H "Authorization: Bearer $TOKEN" | head -c 100
echo "..."
echo ""

# Test 12: Cancel Order
echo "✓ Test 12: Cancel Order #$ORDER_ID"
curl -s -X PUT http://localhost:3000/orders/$ORDER_ID/cancel \
  -H "Authorization: Bearer $TOKEN" | head -c 100
echo "..."
echo ""

# Test 13: Verify Stock Restored
echo "✓ Test 13: Verify Stock Restored"
PRODUCT=$(curl -s http://localhost:3000/products/1)
STOCK=$(echo "$PRODUCT" | grep -o '"stock":[0-9]*' | cut -d':' -f2)
echo "  Current stock: $STOCK (should be 50 again)"
echo ""

echo "============================================"
echo "🎉 All manual tests completed!"
echo "============================================"
