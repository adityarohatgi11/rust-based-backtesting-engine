# API Documentation

## Base URL
```
http://localhost:8080/api/v1
```

## Authentication

All protected endpoints require a JWT token in the Authorization header:
```
Authorization: Bearer <access_token>
```

### Auth Endpoints

#### Register
```http
POST /auth/register
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "SecurePassword123",
  "first_name": "John",
  "last_name": "Doe"
}
```

**Response:**
```json
{
  "user_id": "uuid",
  "email": "user@example.com",
  "access_token": "eyJ...",
  "refresh_token": "eyJ..."
}
```

#### Login
```http
POST /auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "SecurePassword123"
}
```

#### Refresh Token
```http
POST /auth/refresh
Content-Type: application/json

{
  "refresh_token": "eyJ..."
}
```

---

## Market Data

### Get Quote
```http
GET /market/quote/:symbol
```

**Example:** `GET /market/quote/AAPL`

**Response:**
```json
{
  "symbol": "AAPL",
  "bid": "149.95",
  "ask": "150.05",
  "last_price": "150.00",
  "volume": "52300000",
  "spread": "0.10",
  "source": "yahoo",
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### Get Multiple Quotes
```http
GET /market/quotes?symbols=AAPL,GOOGL,BTC
```

### Get Order Book
```http
GET /market/orderbook/:symbol
```

### Get Candles (Historical Data)
```http
GET /market/candles/:symbol?interval=1d&limit=100
```

**Intervals:** `1m`, `5m`, `15m`, `1h`, `4h`, `1d`, `1w`

---

## Orders

### List Orders
```http
GET /orders?limit=50&offset=0
Authorization: Bearer <token>
```

### Create Order
```http
POST /orders
Authorization: Bearer <token>
Content-Type: application/json

{
  "symbol": "AAPL",
  "side": "BUY",
  "quantity": "10",
  "order_type": "LIMIT",
  "limit_price": "150.00"
}
```

**Response:**
```json
{
  "order_id": "uuid",
  "status": "PENDING",
  "created_at": "2024-01-15T10:30:00Z"
}
```

### Get Order
```http
GET /orders/:id
Authorization: Bearer <token>
```

### Cancel Order
```http
DELETE /orders/:id
Authorization: Bearer <token>
```

### List Open Orders
```http
GET /orders/open
Authorization: Bearer <token>
```

---

## Portfolio

### Get Portfolio Overview
```http
GET /portfolio
Authorization: Bearer <token>
```

**Response:**
```json
{
  "total_value": "125000.00",
  "cash_balance": "25000.00",
  "positions_value": "100000.00",
  "day_pnl": "1250.00",
  "day_pnl_percent": "1.01"
}
```

### Get Positions
```http
GET /portfolio/positions
Authorization: Bearer <token>
```

### Get Trade History
```http
GET /portfolio/trades?limit=50
Authorization: Bearer <token>
```

---

## Chat (AI Assistant)

### Send Message
```http
POST /chat
Authorization: Bearer <token>
Content-Type: application/json

{
  "message": "What's the current price of Bitcoin?"
}
```

**Response:**
```json
{
  "session_id": "uuid",
  "message": {
    "role": "assistant",
    "content": "Bitcoin is currently...",
    "timestamp": "2024-01-15T10:30:00Z"
  }
}
```

### Clear Session
```http
DELETE /chat/session
Authorization: Bearer <token>
```

---

## WebSocket

### Connect
```
ws://localhost:8080/ws
```

### Message Types

**Subscribe:**
```json
{
  "type": "subscribe",
  "data": {
    "channels": ["quotes:AAPL", "trades:BTC"]
  }
}
```

**Unsubscribe:**
```json
{
  "type": "unsubscribe",
  "data": {
    "channels": ["quotes:AAPL"]
  }
}
```

**Quote Update (server):**
```json
{
  "type": "quote",
  "data": {
    "symbol": "AAPL",
    "price": "150.25",
    "timestamp": "2024-01-15T10:30:00Z"
  }
}
```

---

## Error Responses

All errors follow this format:
```json
{
  "error": "ERROR_CODE",
  "message": "Human-readable description"
}
```

### Common Error Codes
| Code | HTTP Status | Description |
|------|-------------|-------------|
| `UNAUTHORIZED` | 401 | Invalid or missing token |
| `FORBIDDEN` | 403 | Insufficient permissions |
| `NOT_FOUND` | 404 | Resource not found |
| `VALIDATION_ERROR` | 400 | Invalid input data |
| `RATE_LIMITED` | 429 | Too many requests |
| `INTERNAL_ERROR` | 500 | Server error |

---

## Rate Limits

| Endpoint | Limit |
|----------|-------|
| `/auth/*` | 5 requests/minute |
| `/market/*` | 60 requests/minute |
| `/*` (general) | 100 requests/minute |

Exceeded limits return HTTP 429 with a `Retry-After` header.
