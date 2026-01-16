.PHONY: help setup build test run dev clean docker-up docker-down lint fmt

# Default target
help:
	@echo "Rust Trading Engine - Available Commands"
	@echo "=========================================="
	@echo ""
	@echo "Development:"
	@echo "  make setup       - Install dependencies and setup project"
	@echo "  make build       - Build all crates"
	@echo "  make test        - Run all tests"
	@echo "  make run         - Run the API server"
	@echo "  make dev         - Start dev environment (Docker + server)"
	@echo ""
	@echo "Code Quality:"
	@echo "  make fmt         - Format code"
	@echo "  make lint        - Run clippy linter"
	@echo "  make check       - Run cargo check"
	@echo ""
	@echo "Docker:"
	@echo "  make docker-up   - Start Docker services"
	@echo "  make docker-down - Stop Docker services"
	@echo ""
	@echo "Cleanup:"
	@echo "  make clean       - Clean build artifacts"

# Setup development environment
setup:
	@echo "Setting up development environment..."
	@if ! command -v rustup &> /dev/null; then \
		echo "Installing Rust..."; \
		curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh; \
	fi
	@rustup update
	@rustup component add clippy rustfmt
	@cargo install cargo-watch sqlx-cli
	@cp -n .env.example .env 2>/dev/null || true
	@echo "Setup complete!"

# Build all crates
build:
	@echo "Building all crates..."
	cargo build --workspace

# Build in release mode
build-release:
	@echo "Building release..."
	cargo build --workspace --release

# Run all tests
test:
	@echo "Running tests..."
	cargo test --workspace

# Run tests with output
test-verbose:
	@echo "Running tests (verbose)..."
	cargo test --workspace -- --nocapture

# Run the API server
run:
	@echo "Starting API server..."
	cargo run --bin trading-engine

# Development mode with auto-reload
dev: docker-up
	@echo "Starting development server with auto-reload..."
	cargo watch -x 'run --bin trading-engine'

# Format code
fmt:
	@echo "Formatting code..."
	cargo fmt --all

# Check formatting
fmt-check:
	@echo "Checking format..."
	cargo fmt --all -- --check

# Run clippy linter
lint:
	@echo "Running clippy..."
	cargo clippy --workspace --all-targets -- -D warnings

# Run cargo check
check:
	@echo "Running cargo check..."
	cargo check --workspace

# Start Docker services
docker-up:
	@echo "Starting Docker services..."
	docker-compose up -d
	@echo "Waiting for services to be ready..."
	@sleep 3
	@echo "Services ready!"

# Stop Docker services
docker-down:
	@echo "Stopping Docker services..."
	docker-compose down

# Stop and remove volumes
docker-clean:
	@echo "Cleaning Docker..."
	docker-compose down -v

# Database migrations
migrate:
	@echo "Running database migrations..."
	cargo run --bin trading-cli -- migrate

# Seed database
seed:
	@echo "Seeding database..."
	cargo run --bin trading-cli -- seed

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	@echo "Clean complete!"

# Run all quality checks
quality: fmt-check lint test
	@echo "All quality checks passed!"

# Full CI check
ci: fmt-check lint build test
	@echo "CI checks passed!"
