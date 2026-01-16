# Architecture Overview

This document describes the high-level architecture of the Rust Trading Engine.

## System Overview

```mermaid
graph TB
    subgraph "Frontend"
        UI[Next.js Web App]
    end
    
    subgraph "API Layer"
        API[Axum REST API]
        WS[WebSocket Server]
    end
    
    subgraph "Core Services"
        ME[Matching Engine]
        MD[Market Data]
        PM[Portfolio Manager]
        AI[LLM Service]
        QE[Quant Engine]
    end
    
    subgraph "Data Layer"
        PG[(PostgreSQL)]
        RD[(Redis)]
    end
    
    subgraph "External"
        BN[Binance API]
        YF[Yahoo Finance]
        OL[Ollama/LLM]
    end
    
    UI --> API
    UI --> WS
    API --> ME
    API --> PM
    API --> AI
    API --> QE
    WS --> MD
    ME --> PG
    PM --> PG
    MD --> RD
    MD --> BN
    MD --> YF
    AI --> OL
```

## Crate Dependency Graph

```mermaid
graph BT
    common[common]
    core[core-engine]
    market[market-data]
    persist[persistence]
    auth[auth]
    quant[quant]
    llm[llm-service]
    portfolio[portfolio]
    api[api-server]
    cli[cli]
    
    core --> common
    market --> common
    persist --> common
    auth --> common
    quant --> common
    quant --> market
    llm --> common
    portfolio --> common
    portfolio --> persist
    api --> common
    api --> core
    api --> market
    api --> persist
    api --> auth
    api --> quant
    api --> llm
    api --> portfolio
    cli --> common
    cli --> persist
```

## Crate Descriptions

### Core Crates

| Crate | Purpose | Key Types |
|-------|---------|-----------|
| **common** | Shared types and utilities | `Order`, `Trade`, `Symbol`, `Money` |
| **core-engine** | Order matching engine | `OrderBook`, `MatchingEngine`, `PriceLevel` |
| **market-data** | Real-time market data | `MarketDataService`, `BinanceProvider`, `YahooProvider` |
| **persistence** | Database and caching | `PostgresPool`, `RedisCache` |

### Feature Crates

| Crate | Purpose | Key Types |
|-------|---------|-----------|
| **auth** | JWT authentication | `JwtService`, `Claims`, `PasswordHasher` |
| **portfolio** | Portfolio management | `Portfolio`, `Position`, `TradeHistory` |
| **quant** | Quantitative analysis | `BacktestEngine`, `MonteCarloEngine`, `MLSignal` |
| **llm-service** | AI trading assistant | `TradingAgent`, `LLMProvider` |

### Application Crates

| Crate | Purpose |
|-------|---------|
| **api-server** | REST API and WebSocket server |
| **cli** | Command-line tools |

## Data Flow

### Order Execution

```mermaid
sequenceDiagram
    participant U as User
    participant API as API Server
    participant ME as Matching Engine
    participant OB as Order Book
    participant DB as PostgreSQL
    
    U->>API: Submit Order
    API->>API: Validate Order
    API->>ME: Process Order
    ME->>OB: Add to Book
    OB->>OB: Match Orders
    OB-->>ME: Trade Events
    ME->>DB: Persist Trade
    ME-->>API: Order Confirmation
    API-->>U: Response
```

### Market Data Flow

```mermaid
sequenceDiagram
    participant BN as Binance
    participant YF as Yahoo
    participant MD as Market Data Service
    participant RD as Redis Cache
    participant WS as WebSocket
    participant UI as Frontend
    
    BN->>MD: Price Update
    YF->>MD: Price Update
    MD->>MD: Normalize Data
    MD->>RD: Cache Quote
    MD->>WS: Broadcast
    WS->>UI: Real-time Update
```

## Key Design Decisions

### 1. Rust for Core Engine

**Decision:** Use Rust for the trading engine core.

**Rationale:**
- Memory safety without garbage collection
- Predictable latency (no GC pauses)
- Strong type system for financial data integrity
- Excellent concurrency primitives (Tokio async runtime)

### 2. Decimal for Money

**Decision:** Use `rust_decimal` for all monetary values.

**Rationale:**
- Floating-point can't represent decimal fractions exactly (0.1 + 0.2 ≠ 0.3)
- Financial calculations require exact precision
- `rust_decimal` provides 128-bit precision

### 3. Workspace Organization

**Decision:** Monorepo with Cargo workspace.

**Rationale:**
- Shared dependencies and consistent versioning
- Easy cross-crate refactoring
- Single CI/CD pipeline
- Clear module boundaries

### 4. Paper Trading Only

**Decision:** No real money integration.

**Rationale:**
- Educational platform focus
- Avoids regulatory complexity
- Safe experimentation environment

## Error Handling

The codebase uses a layered error approach:

- **`thiserror`**: For library crates with typed errors
- **`anyhow`**: For application crates (api-server, cli)

```rust
// Library error (thiserror)
#[derive(Debug, thiserror::Error)]
pub enum OrderError {
    #[error("Invalid quantity: {0}")]
    InvalidQuantity(Decimal),
    #[error("Order not found: {0}")]
    NotFound(OrderId),
}

// Application error (anyhow)
fn process_order(order: Order) -> anyhow::Result<Trade> {
    // ...
}
```

## Performance Considerations

### Order Book

- Uses `BTreeMap` for sorted price levels (O(log n) insert/lookup)
- Price-time priority matching
- Lock-free reads where possible with `DashMap`

### Market Data

- Redis caching for frequently accessed quotes
- WebSocket streaming for real-time data
- Rate limiting to respect API quotas

### Database

- Connection pooling with SQLx
- Prepared statements for frequent queries
- Indexed columns for order/trade lookups

## Security

- JWT tokens for API authentication
- Argon2 password hashing
- Rate limiting with `governor`
- CORS configuration
- Input validation with `validator`

## Testing Strategy

| Level | Tools | Coverage |
|-------|-------|----------|
| Unit | `#[test]`, `mockall` | Core logic |
| Integration | `tokio-test`, `wiremock` | API endpoints |
| Load | Custom benchmarks | Performance |
| Security | `cargo audit` | Dependencies |
