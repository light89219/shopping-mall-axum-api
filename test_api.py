#!/usr/bin/env python3
"""
E2E API Test Script for Shopping Mall Rust API
Tests the complete workflow from registration to order cancellation
"""

import requests
import json
import sys
from typing import Optional

BASE_URL = "http://localhost:3000"

class Colors:
    GREEN = '\033[92m'
    RED = '\033[91m'
    YELLOW = '\033[93m'
    BLUE = '\033[94m'
    END = '\033[0m'

def log_success(msg: str):
    print(f"{Colors.GREEN}✓ {msg}{Colors.END}")

def log_error(msg: str):
    print(f"{Colors.RED}✗ {msg}{Colors.END}")

def log_info(msg: str):
    print(f"{Colors.BLUE}ℹ {msg}{Colors.END}")

def log_test(msg: str):
    print(f"{Colors.YELLOW}▶ {msg}{Colors.END}")

class APITester:
    def __init__(self):
        self.token: Optional[str] = None
        self.user_id: Optional[int] = None
        self.category_id: Optional[int] = None
        self.product_id: Optional[int] = None
        self.cart_id: Optional[int] = None
        self.order_id: Optional[int] = None
        self.tests_passed = 0
        self.tests_failed = 0

    def assert_status(self, response: requests.Response, expected: int, test_name: str):
        if response.status_code == expected:
            self.tests_passed += 1
            log_success(f"{test_name} - Status: {response.status_code}")
            return True
        else:
            self.tests_failed += 1
            log_error(f"{test_name} - Expected {expected}, got {response.status_code}")
            try:
                print(f"  Response: {response.json()}")
            except:
                print(f"  Response: {response.text}")
            return False

    def test_register(self):
        log_test("Test 1: Register User")
        response = requests.post(f"{BASE_URL}/auth/register", json={
            "email": "test@example.com",
            "password": "password123",
            "name": "Test User",
            "phone": "010-1234-5678",
            "address": "Seoul, Korea"
        })
        
        if self.assert_status(response, 201, "Register"):
            data = response.json()
            self.token = data.get("access_token")
            self.user_id = data.get("user", {}).get("id")
            log_info(f"User ID: {self.user_id}")
            log_info(f"Token: {self.token[:20]}...")

    def test_login(self):
        log_test("Test 2: Login")
        response = requests.post(f"{BASE_URL}/auth/login", json={
            "email": "test@example.com",
            "password": "password123"
        })
        
        if self.assert_status(response, 200, "Login"):
            data = response.json()
            log_info(f"Login successful for: {data.get('user', {}).get('email')}")

    def test_get_me(self):
        log_test("Test 3: Get Current User Profile")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.get(f"{BASE_URL}/users/me", headers=headers)
        
        if self.assert_status(response, 200, "Get Me"):
            data = response.json()
            log_info(f"User name: {data.get('name')}")

    def test_get_me_unauthorized(self):
        log_test("Test 4: Get Me Without Token (Should Fail)")
        response = requests.get(f"{BASE_URL}/users/me")
        self.assert_status(response, 401, "Unauthorized Access")

    def test_create_category(self):
        log_test("Test 5: Create Category")
        response = requests.post(f"{BASE_URL}/categories", json={
            "name": "Electronics",
            "description": "Electronic devices and accessories"
        })
        
        if self.assert_status(response, 201, "Create Category"):
            data = response.json()
            self.category_id = data.get("id")
            log_info(f"Category ID: {self.category_id}")

    def test_get_categories(self):
        log_test("Test 6: Get All Categories")
        response = requests.get(f"{BASE_URL}/categories")
        
        if self.assert_status(response, 200, "Get Categories"):
            data = response.json()
            log_info(f"Total categories: {len(data)}")

    def test_create_product(self):
        log_test("Test 7: Create Product")
        response = requests.post(f"{BASE_URL}/products", json={
            "name": "iPhone 15 Pro",
            "description": "Latest iPhone model",
            "price": 1500000.0,
            "stock": 50,
            "category_id": self.category_id,
            "image_url": "https://example.com/iphone.jpg"
        })
        
        if self.assert_status(response, 201, "Create Product"):
            data = response.json()
            self.product_id = data.get("id")
            log_info(f"Product ID: {self.product_id}, Stock: {data.get('stock')}")

    def test_get_products(self):
        log_test("Test 8: Get All Products")
        response = requests.get(f"{BASE_URL}/products")
        
        if self.assert_status(response, 200, "Get Products"):
            data = response.json()
            log_info(f"Total products: {len(data)}")

    def test_add_to_cart(self):
        log_test("Test 9: Add Product to Cart")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.post(f"{BASE_URL}/cart", 
            headers=headers,
            json={
                "product_id": self.product_id,
                "quantity": 2
            })
        
        if self.assert_status(response, 201, "Add to Cart"):
            data = response.json()
            self.cart_id = data.get("id")
            log_info(f"Cart ID: {self.cart_id}, Quantity: {data.get('quantity')}")

    def test_get_cart(self):
        log_test("Test 10: Get Cart")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.get(f"{BASE_URL}/cart", headers=headers)
        
        if self.assert_status(response, 200, "Get Cart"):
            data = response.json()
            log_info(f"Cart items: {len(data)}")

    def test_update_cart(self):
        log_test("Test 11: Update Cart Quantity")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.put(f"{BASE_URL}/cart/{self.cart_id}",
            headers=headers,
            json={"quantity": 3})
        
        if self.assert_status(response, 200, "Update Cart"):
            data = response.json()
            log_info(f"New quantity: {data.get('quantity')}")

    def test_add_to_cart_insufficient_stock(self):
        log_test("Test 12: Add to Cart - Insufficient Stock (Should Fail)")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.put(f"{BASE_URL}/cart/{self.cart_id}",
            headers=headers,
            json={"quantity": 100})
        
        self.assert_status(response, 400, "Stock Validation")

    def test_create_order_from_cart(self):
        log_test("Test 13: Create Order from Cart")
        headers = {"Authorization": f"Bearer {self.token}"}
        
        # First, make sure cart has 3 items
        requests.put(f"{BASE_URL}/cart/{self.cart_id}",
            headers=headers,
            json={"quantity": 3})
        
        response = requests.post(f"{BASE_URL}/orders/from-cart",
            headers=headers,
            json={"shipping_address": "Seoul, Gangnam-gu"})
        
        if self.assert_status(response, 201, "Create Order"):
            data = response.json()
            self.order_id = data.get("id")
            log_info(f"Order ID: {self.order_id}")
            log_info(f"Total Amount: {data.get('total_amount')}")
            log_info(f"Order Items: {len(data.get('items', []))}")

    def test_verify_cart_empty(self):
        log_test("Test 14: Verify Cart is Empty After Order")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.get(f"{BASE_URL}/cart", headers=headers)
        
        if self.assert_status(response, 200, "Get Cart"):
            data = response.json()
            if len(data) == 0:
                log_success("Cart is empty as expected")
                self.tests_passed += 1
            else:
                log_error(f"Cart should be empty but has {len(data)} items")
                self.tests_failed += 1

    def test_verify_stock_deducted(self):
        log_test("Test 15: Verify Product Stock Deducted")
        response = requests.get(f"{BASE_URL}/products/{self.product_id}")
        
        if self.assert_status(response, 200, "Get Product"):
            data = response.json()
            stock = data.get("stock")
            expected_stock = 50 - 3  # Original 50, ordered 3
            if stock == expected_stock:
                log_success(f"Stock correctly deducted: {stock}")
                self.tests_passed += 1
            else:
                log_error(f"Stock should be {expected_stock} but is {stock}")
                self.tests_failed += 1

    def test_get_my_orders(self):
        log_test("Test 16: Get My Orders")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.get(f"{BASE_URL}/orders/my-orders", headers=headers)
        
        if self.assert_status(response, 200, "Get My Orders"):
            data = response.json()
            log_info(f"Total orders: {len(data)}")

    def test_cancel_order(self):
        log_test("Test 17: Cancel Order")
        headers = {"Authorization": f"Bearer {self.token}"}
        response = requests.put(f"{BASE_URL}/orders/{self.order_id}/cancel",
            headers=headers)
        
        if self.assert_status(response, 200, "Cancel Order"):
            data = response.json()
            log_info(f"Order status: {data.get('status')}")

    def test_verify_stock_restored(self):
        log_test("Test 18: Verify Stock Restored After Cancellation")
        response = requests.get(f"{BASE_URL}/products/{self.product_id}")
        
        if self.assert_status(response, 200, "Get Product"):
            data = response.json()
            stock = data.get("stock")
            if stock == 50:  # Should be back to original
                log_success(f"Stock correctly restored: {stock}")
                self.tests_passed += 1
            else:
                log_error(f"Stock should be 50 but is {stock}")
                self.tests_failed += 1

    def run_all_tests(self):
        print("\n" + "="*60)
        print("🧪 Shopping Mall Rust API - E2E Test Suite")
        print("="*60 + "\n")

        try:
            self.test_register()
            self.test_login()
            self.test_get_me()
            self.test_get_me_unauthorized()
            self.test_create_category()
            self.test_get_categories()
            self.test_create_product()
            self.test_get_products()
            self.test_add_to_cart()
            self.test_get_cart()
            self.test_update_cart()
            self.test_add_to_cart_insufficient_stock()
            self.test_create_order_from_cart()
            self.test_verify_cart_empty()
            self.test_verify_stock_deducted()
            self.test_get_my_orders()
            self.test_cancel_order()
            self.test_verify_stock_restored()

        except Exception as e:
            log_error(f"Test suite failed with exception: {str(e)}")
            import traceback
            traceback.print_exc()
            self.tests_failed += 1

        print("\n" + "="*60)
        print("📊 Test Results")
        print("="*60)
        print(f"{Colors.GREEN}Passed: {self.tests_passed}{Colors.END}")
        print(f"{Colors.RED}Failed: {self.tests_failed}{Colors.END}")
        print(f"Total:  {self.tests_passed + self.tests_failed}")
        print("="*60 + "\n")

        if self.tests_failed == 0:
            print(f"{Colors.GREEN}🎉 All tests passed!{Colors.END}\n")
            return 0
        else:
            print(f"{Colors.RED}❌ Some tests failed{Colors.END}\n")
            return 1

def main():
    try:
        # Test if server is running
        response = requests.get(f"{BASE_URL}/categories", timeout=2)
    except requests.exceptions.ConnectionError:
        log_error("Cannot connect to the API server")
        log_info("Make sure the server is running on http://localhost:3000")
        log_info("Run: cargo run")
        return 1
    except Exception as e:
        log_error(f"Unexpected error: {e}")
        return 1

    tester = APITester()
    return tester.run_all_tests()

if __name__ == "__main__":
    sys.exit(main())