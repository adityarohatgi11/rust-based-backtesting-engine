# Testing Guide

## Overview

This project includes a comprehensive testing suite covering:

- **Functional Testing**: Unit, Integration, System, UAT, Smoke, Regression
- **Non-Functional Testing**: Performance, Load, Stress, Security, Usability, Compatibility
- **Testing Approaches**: Automation, Black Box, White Box, Grey Box

## Quick Start

```bash
# Run all Rust tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test
cargo test test_order_matching

# Run frontend tests
cd frontend && npm test

# Run E2E tests
cd frontend && npm run test:e2e
```

## Test Categories

### 1. Unit Tests

```bash
# Rust unit tests
cargo test --lib

# Frontend unit tests
cd frontend && npm test
```

**Coverage:**
- Types (Asset, Order, Money, Quote)
- Validation utilities
- Order matching logic
- Store actions (Zustand)
- UI components

### 2. Integration Tests

```bash
# Requires database
cargo test --test '*'
```

**Coverage:**
- API endpoints
- Database operations
- Redis caching
- Auth flows

### 3. Security Tests

```bash
# Dependency vulnerabilities
cargo audit

# Security test suite
cargo test --test security_tests
```

**Coverage:**
- SQL injection prevention
- XSS prevention
- Auth bypass attempts
- Rate limiting
- Input validation

### 4. Performance Tests

```bash
# Rust benchmarks
cargo bench

# View results
open target/criterion/report/index.html
```

**Metrics:**
- Order matching: <1ms
- API latency: <50ms p95
- Decimal operations
- Collection performance

### 5. Load Tests

```bash
# Install k6
brew install k6  # macOS

# Normal load (100 users)
k6 run tests/load/scenarios/normal_load.js

# Stress test (1000 users)
k6 run tests/load/scenarios/stress_test.js
```

### 6. E2E Tests

```bash
cd frontend

# Install Playwright
npx playwright install

# Run tests
npm run test:e2e

# With UI
npm run test:e2e:ui

# View report
npm run test:e2e:report
```

## CI/CD Pipeline

Tests run automatically on:
- Every push to `main` or `develop`
- Every pull request
- Nightly (full regression)

See `.github/workflows/testing.yml`

## Coverage Requirements

| Metric | Target |
|--------|--------|
| Line Coverage | ≥80% |
| Branch Coverage | ≥70% |
| Function Coverage | ≥70% |

Generate coverage report:
```bash
cargo tarpaulin --out Html
open tarpaulin-report.html
```

## Test Structure

```
tests/
├── unit/               # Unit tests
│   ├── common_tests.rs
│   └── core_engine_tests.rs
├── integration/        # Integration tests
│   └── api_tests.rs
├── security/           # Security tests
│   └── security_tests.rs
├── functional/         # System/UAT/Smoke tests
│   └── smoke_tests.rs
├── load/               # Load testing (k6)
│   └── scenarios/
└── lib.rs              # Test module definitions

frontend/tests/
├── e2e/                # Playwright E2E
│   └── smoke.spec.ts
└── __tests__/          # Jest unit tests
```

## Writing Tests

### Rust Unit Test
```rust
#[test]
fn test_example() {
    let result = function_under_test();
    assert_eq!(result, expected);
}
```

### Async Test
```rust
#[tokio::test]
async fn test_async_example() {
    let result = async_function().await;
    assert!(result.is_ok());
}
```

### Frontend Test
```typescript
import { render, screen } from '@testing-library/react';

test('renders component', () => {
    render(<Component />);
    expect(screen.getByText('Hello')).toBeInTheDocument();
});
```

### E2E Test
```typescript
import { test, expect } from '@playwright/test';

test('user can login', async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[name="email"]', 'test@example.com');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL('/dashboard');
});
```

## Troubleshooting

**Database tests fail:**
```bash
docker-compose up -d postgres redis
```

**E2E tests fail:**
```bash
cd frontend
npm run dev &  # Start server first
npm run test:e2e
```

**Load tests fail:**
```bash
cargo run --bin api-server &  # Start server
k6 run tests/load/scenarios/normal_load.js
```
