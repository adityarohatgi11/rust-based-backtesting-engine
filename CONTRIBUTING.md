# Contributing

Thank you for your interest in contributing to the Rust Trading Engine. This guide will help you get started.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Code Standards](#code-standards)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)

---

## Code of Conduct

This project maintains a welcoming environment for all contributors. Please be respectful, constructive, and professional in all interactions.

## Getting Started

### Prerequisites

| Requirement | Version | Purpose |
|-------------|---------|---------|
| Rust | 1.75+ | Backend development |
| Node.js | 18+ | Frontend development |
| Docker | Latest | Infrastructure services |
| Git | Latest | Version control |

### Initial Setup

```bash
# Clone your fork
git clone https://github.com/YOUR_USERNAME/rust-based-backtesting-engine.git
cd rust-based-backtesting-engine

# Add upstream remote
git remote add upstream https://github.com/ORIGINAL_OWNER/rust-based-backtesting-engine.git

# Start infrastructure services
docker-compose up -d postgres redis

# Verify backend builds and tests pass
cargo build --workspace
cargo test --workspace

# Verify frontend builds
cd frontend && npm install && npm run build
```

## Development Workflow

### 1. Sync with upstream

```bash
git fetch upstream
git checkout main
git merge upstream/main
```

### 2. Create a feature branch

```bash
git checkout -b feature/your-feature-name
```

Use descriptive branch names:
- `feature/add-stop-loss-orders`
- `fix/websocket-reconnection`
- `docs/improve-api-reference`

### 3. Make your changes

Write clean, tested code. Run quality checks frequently:

```bash
# Rust
cargo fmt --all
cargo clippy --workspace -- -D warnings
cargo test --workspace

# Frontend
cd frontend
npm run lint
npm run test
```

### 4. Commit with clear messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

**Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

**Examples:**
- `feat(quant): add Sortino ratio calculation`
- `fix(api): handle null portfolio gracefully`
- `docs(readme): update quick start instructions`

### 5. Push and open a Pull Request

```bash
git push origin feature/your-feature-name
```

Open a PR against the `main` branch with a clear description of your changes.

## Code Standards

### Rust

| Standard | Requirement |
|----------|-------------|
| Formatting | `cargo fmt` (enforced in CI) |
| Linting | `cargo clippy` with no warnings |
| Documentation | All public APIs must have doc comments |
| Testing | New features require unit tests |
| Error Handling | Use `thiserror` for libraries, `anyhow` for applications |

**Example documentation:**

```rust
/// Calculates the Sharpe ratio for a series of returns.
///
/// # Arguments
///
/// * `returns` - Daily returns as decimal values
/// * `risk_free_rate` - Annual risk-free rate (default: 0.02)
///
/// # Returns
///
/// Annualized Sharpe ratio, or `None` if insufficient data.
pub fn sharpe_ratio(returns: &[f64], risk_free_rate: f64) -> Option<f64> {
    // implementation
}
```

### TypeScript

| Standard | Requirement |
|----------|-------------|
| Type Safety | Strict mode enabled, no `any` types |
| Linting | ESLint configuration must pass |
| Components | Functional components with hooks |
| Exports | Prefer named exports over default |

## Pull Request Process

### Before submitting

- [ ] Code compiles without warnings
- [ ] All tests pass locally
- [ ] New code has appropriate test coverage
- [ ] Documentation is updated if needed
- [ ] CHANGELOG.md is updated for user-facing changes
- [ ] Commit messages follow conventions

### Review process

1. A maintainer will review your PR within a few days
2. Address any requested changes
3. Once approved, a maintainer will merge your PR

### What we look for

- **Correctness**: Does the code do what it claims?
- **Testing**: Are edge cases covered?
- **Performance**: Are there any obvious inefficiencies?
- **Clarity**: Is the code readable and well-documented?
- **Consistency**: Does it follow existing patterns?

## Issue Guidelines

### Bug Reports

Please include:

1. **Environment**: OS, Rust version, Node.js version
2. **Steps to reproduce**: Minimal, complete steps
3. **Expected behavior**: What should happen
4. **Actual behavior**: What actually happens
5. **Logs**: Relevant error messages or stack traces

### Feature Requests

Please include:

1. **Problem**: What problem does this solve?
2. **Proposal**: How would you solve it?
3. **Alternatives**: What other approaches did you consider?
4. **Scope**: Is this a small fix or a major addition?

---

## Questions?

If you have questions not covered here, please open an issue with the `question` label or start a discussion.

We appreciate every contribution, from fixing typos to implementing major features. Thank you for helping improve this project.
