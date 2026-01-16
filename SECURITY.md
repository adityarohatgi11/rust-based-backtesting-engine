# Security Policy

## Supported Versions

| Version | Support Status |
|---------|----------------|
| 0.1.x   | Actively supported |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability:

1. **Do not** open a public GitHub issue
2. Email the maintainers privately at `security@example.com`
3. Include the following information:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact assessment
   - Suggested remediation (if any)

**Response timeline:**
- Initial acknowledgment: Within 48 hours
- Status update: Within 7 days
- Resolution target: Within 30 days (severity dependent)

## Security Architecture

### Authentication

| Mechanism | Implementation | Notes |
|-----------|----------------|-------|
| Token Format | JWT (JSON Web Tokens) | Stateless, signed with HS256 |
| Access Token Expiry | 1 hour | Short-lived for security |
| Refresh Token Expiry | 7 days | Stored securely, rotated on use |
| Password Hashing | Argon2id | OWASP recommended, memory-hard |
| Password Policy | Enforced | Minimum 8 chars, complexity required |

### API Security

| Protection | Implementation |
|------------|----------------|
| Rate Limiting | 10 requests/second (API), 5 requests/minute (auth) |
| Input Validation | All endpoints validate and sanitize input |
| SQL Injection | Prevented via parameterized queries (SQLx) |
| XSS Protection | Content-Type enforcement, output encoding |
| CORS | Configured for allowed origins only |

**Security Headers:**
- `X-Frame-Options: DENY`
- `X-Content-Type-Options: nosniff`
- `X-XSS-Protection: 1; mode=block`
- `Strict-Transport-Security: max-age=31536000`

### Infrastructure Security

| Layer | Measures |
|-------|----------|
| Containers | Non-root users, minimal base images |
| Secrets | Environment variables, not in code or logs |
| Network | Docker network isolation, internal service mesh |
| Monitoring | Health checks, anomaly detection |

### Data Protection

| Concern | Implementation |
|---------|----------------|
| Data in Transit | TLS 1.3 for all connections |
| Data at Rest | PostgreSQL and Redis encryption |
| Sensitive Data | Never logged, masked in errors |
| Session Management | Secure cookies, HTTP-only flags |

## Deployment Security Checklist

Before deploying to production:

- [ ] Generate strong secrets: `openssl rand -base64 32`
- [ ] Enable HTTPS with valid TLS certificate
- [ ] Configure firewall to expose only necessary ports
- [ ] Set up log aggregation and monitoring
- [ ] Enable automated security updates
- [ ] Configure database backups
- [ ] Review and restrict CORS origins
- [ ] Enable rate limiting
- [ ] Set appropriate JWT expiration times

## Dependency Management

We use the following tools to maintain secure dependencies:

- **cargo audit**: Automated vulnerability scanning in CI
- **Dependabot/Renovate**: Automated dependency updates
- **MSRV Policy**: Minimum Supported Rust Version ensures compatibility

## Disclaimer

**This is a paper trading platform for educational purposes only.**

- No real financial transactions are processed
- No real money is at risk
- Do not store actual financial account credentials
- Not intended for production trading use

---

For questions about security, contact `security@example.com`.
