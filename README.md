# Rust Trading Engine

**A high-performance algorithmic trading platform combining the speed of Rust with modern AI capabilities.**

[![CI](https://github.com/adityarohatgi11/rust-based-backtesting-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/adityarohatgi11/rust-based-backtesting-engine/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/adityarohatgi11/rust-based-backtesting-engine/branch/main/graph/badge.svg)](https://codecov.io/gh/adityarohatgi11/rust-based-backtesting-engine)
![License](https://img.shields.io/badge/license-MIT-green)
![Rust](https://img.shields.io/badge/rust-1.75+-orange)
![TypeScript](https://img.shields.io/badge/typescript-5.0+-blue)

---

## Why This Project?

Traditional trading platforms sacrifice either performance or developer experience. This project proves you can have both: a **sub-50ms latency** backend written in Rust, paired with a **modern React frontend** and **AI-powered insights** — all running as a paper trading platform for risk-free experimentation.

## Key Features

| Feature | Description |
|---------|-------------|
| **Order Matching Engine** | Price-time priority matching with support for Market, Limit, Stop, and Stop-Limit orders |
| **Real-Time Market Data** | Live streaming from Binance (crypto) and Yahoo Finance (equities) |
| **Quantitative Analysis** | Backtesting engine with Monte Carlo simulations, walk-forward optimization, and risk metrics |
| **AI Trading Assistant** | LLM-powered insights using Ollama with Llama 3 for natural language market analysis |
| **Paper Trading** | Practice strategies with a $100,000 virtual portfolio — no real money at risk |
| **Production Ready** | JWT authentication, Argon2 password hashing, rate limiting, and comprehensive logging |

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Next.js Frontend                         │
├─────────────────────────────────────────────────────────────────┤
│                    REST API  │  WebSocket                       │
├─────────────────────────────────────────────────────────────────┤
│  Matching    │  Market   │  Portfolio  │  Quant   │    LLM     │
│   Engine     │   Data    │   Manager   │  Engine  │  Service   │
├─────────────────────────────────────────────────────────────────┤
│              PostgreSQL              │          Redis           │
└─────────────────────────────────────────────────────────────────┘
```

For detailed architecture documentation, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Quick Start

### Prerequisites

- Rust 1.75 or later
- Node.js 18 or later
- Docker and Docker Compose

### Development Setup

```bash
# Clone the repository
git clone https://github.com/adityarohatgi11/rust-based-backtesting-engine.git
cd rust-based-backtesting-engine

# Start PostgreSQL and Redis
docker-compose up -d postgres redis

# Run the backend (in one terminal)
cargo run --bin api-server

# Run the frontend (in another terminal)
cd frontend && npm install && npm run dev
```

The application will be available at **http://localhost:3000**.

**Demo credentials:** `test@example.com` / `TestPassword123`

## Project Structure

```
rust-based-backtesting-engine/
├── crates/
│   ├── common/         # Shared types, error handling, utilities
│   ├── core-engine/    # Order book and matching engine
│   ├── market-data/    # Binance and Yahoo Finance integrations
│   ├── quant/          # Backtesting, Monte Carlo, risk metrics
│   ├── llm-service/    # AI assistant with multiple LLM providers
│   ├── persistence/    # PostgreSQL and Redis data layer
│   ├── auth/           # JWT tokens and password hashing
│   ├── api-server/     # Axum REST API and WebSocket server
│   └── cli/            # Command-line administration tools
├── frontend/           # Next.js 14 application
├── infrastructure/     # Docker, Nginx, Prometheus, Grafana
├── docs/               # Technical documentation
└── tests/              # Integration and load tests
```

## Technology Stack

### Backend

| Component | Technology | Purpose |
|-----------|------------|---------|
| Runtime | Rust + Tokio | Async, zero-cost abstractions |
| Framework | Axum | Ergonomic, modular web framework |
| Database | PostgreSQL + SQLx | Type-safe, compile-time checked queries |
| Cache | Redis | Session storage, rate limiting, pub/sub |
| Auth | JWT + Argon2 | Stateless authentication, secure hashing |

### Frontend

| Component | Technology | Purpose |
|-----------|------------|---------|
| Framework | Next.js 14 | Server components, app router |
| Styling | Tailwind CSS | Utility-first, responsive design |
| State | Zustand | Minimal, scalable state management |
| Data | React Query | Caching, background updates, optimistic UI |

## Development

```bash
make dev      # Start full development environment
make test     # Run all tests
make lint     # Run Clippy and ESLint
make fmt      # Format Rust and TypeScript code
make build    # Build optimized release binaries
```

## Deployment

### Docker (Recommended)

```bash
# Production deployment with all services
docker-compose -f docker-compose.prod.yml up -d --build

# Service endpoints:
# - Frontend:   http://localhost:3000
# - API:        http://localhost:8080
# - Grafana:    http://localhost:3001
# - Prometheus: http://localhost:9090
```

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) for detailed deployment instructions.

## Documentation

| Document | Description |
|----------|-------------|
| [Architecture](docs/ARCHITECTURE.md) | System design, data flow, and design decisions |
| [API Reference](docs/API.md) | REST endpoints and WebSocket events |
| [Deployment](docs/DEPLOYMENT.md) | Production deployment guide |
| [Testing](docs/TESTING.md) | Testing strategy and commands |
| [Contributing](CONTRIBUTING.md) | How to contribute to the project |
| [Security](SECURITY.md) | Security policy and vulnerability reporting |

## Roadmap

**Completed:**
- Core order matching engine with price-time priority
- Real-time market data from multiple providers
- Backtesting engine with Monte Carlo simulations
- AI-powered trading assistant
- Production-ready authentication and security
- Docker deployment with monitoring

**In Progress:**
- Mobile application (React Native)
- TradingView chart integration
- Social trading and strategy sharing

## Contributing

We welcome contributions from the community. Please read our [Contributing Guide](CONTRIBUTING.md) before submitting a pull request.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Disclaimer

**This is a paper trading platform designed for educational and research purposes.**

- No real money is involved in any transactions
- This software does not constitute financial advice
- Past performance does not guarantee future results
- Use at your own risk

---

**Questions?** Open an issue or start a discussion. We're here to help.
