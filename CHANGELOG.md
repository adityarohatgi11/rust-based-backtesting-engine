# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added

- **Architecture documentation**: Comprehensive system design documentation with Mermaid diagrams (`docs/ARCHITECTURE.md`)
- **CI/CD enhancements**:
  - Code coverage reporting with Codecov integration
  - Security vulnerability scanning via `cargo audit`
  - Minimum Supported Rust Version (MSRV) verification
- **Developer tooling**:
  - GitHub issue templates for bugs and feature requests
  - Pull request template with review checklist
  - `rust-toolchain.toml` for reproducible builds
  - Release workflow documentation (`.agent/workflows/release.md`)

### Fixed

- Percentile calculation accuracy in Monte Carlo distribution statistics
- RSI indicator test assertions for edge cases
- Clippy warnings for manually implemented `Default` traits

### Changed

- Enhanced crate-level documentation with usage examples
- Improved README with professional formatting and architecture overview

---

## [0.1.0] - 2026-01-16

Initial release of the Rust Trading Engine.

### Added

- **Core Trading Engine**
  - Order matching engine with price-time priority
  - Support for Market, Limit, Stop, and Stop-Limit order types
  - Time-in-force options: GTC, IOC, FOK, DAY

- **Market Data Integration**
  - Binance WebSocket streaming for cryptocurrency prices
  - Yahoo Finance API for equity and ETF data
  - Unified market data aggregation layer

- **Quantitative Analysis**
  - Backtesting engine with configurable strategies
  - Monte Carlo simulations for robustness testing
  - Walk-forward optimization framework
  - Risk metrics: VaR, CVaR, Sharpe, Sortino, Calmar, Max Drawdown
  - ML signal generation and feature importance analysis

- **AI Trading Assistant**
  - Multi-provider LLM support (Ollama, OpenAI, Anthropic, Groq)
  - Natural language market analysis
  - Trading insight generation

- **Authentication and Security**
  - JWT-based stateless authentication
  - Argon2 password hashing
  - Rate limiting with configurable thresholds

- **Web Application**
  - Next.js 14 frontend with App Router
  - Real-time portfolio dashboard
  - Order placement and management interface
  - Dark mode with glassmorphism design

- **Infrastructure**
  - PostgreSQL persistence with SQLx
  - Redis caching and session storage
  - Docker Compose deployment
  - Prometheus metrics and Grafana dashboards

---

[Unreleased]: https://github.com/adityarohatgi11/rust-based-backtesting-engine/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/adityarohatgi11/rust-based-backtesting-engine/releases/tag/v0.1.0
