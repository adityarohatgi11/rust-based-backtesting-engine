---
description: How to create a new release with proper versioning
---

# Release Workflow

## Pre-Release Checklist

1. Ensure all tests pass:
```bash
cargo test --workspace
```

2. Ensure clippy is clean:
```bash
cargo clippy --workspace --all-targets -- -D warnings
```

3. Ensure code is formatted:
```bash
cargo fmt --all
```

## Version Bump

4. Update version in `Cargo.toml` (workspace section):
```toml
[workspace.package]
version = "X.Y.Z"  # Update this
```

5. Update `CHANGELOG.md`:
   - Move items from `[Unreleased]` to a new version section
   - Add the release date
   - Update the comparison links at the bottom

Example:
```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- New feature description

### Fixed  
- Bug fix description
```

## Commit and Tag

// turbo
6. Stage all changes:
```bash
git add .
```

7. Commit with release message:
```bash
git commit -m "chore: release vX.Y.Z"
```

// turbo
8. Create annotated tag:
```bash
git tag -a vX.Y.Z -m "Release vX.Y.Z: Brief description"
```

## Push to GitHub

9. Push commits and tags:
```bash
git push origin main --tags
```

## Create GitHub Release (Optional)

10. Go to GitHub → Releases → "Create a new release"
    - Select the tag you just pushed
    - Title: `vX.Y.Z`
    - Description: Copy from CHANGELOG.md
    - Publish release

## Versioning Guidelines

| Change Type | Version Bump | Example |
|-------------|--------------|---------|
| Breaking API change | MAJOR (X.0.0) | Removing a public function |
| New feature | MINOR (0.X.0) | Adding new trading strategy |
| Bug fix | PATCH (0.0.X) | Fixing calculation error |

## Commit Message Prefixes

- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation only
- `chore:` - Maintenance (CI, deps, release)
- `refactor:` - Code restructure (no behavior change)
- `test:` - Adding/updating tests
- `perf:` - Performance improvement
