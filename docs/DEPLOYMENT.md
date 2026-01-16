# Deployment Guide

## Prerequisites

- Docker 20.10+
- Docker Compose 2.0+
- Domain name (for production)
- SSL certificate (Let's Encrypt recommended)

## Quick Start (Development)

```bash
# Start all services
docker-compose up -d

# View logs
docker-compose logs -f

# Stop services
docker-compose down
```

## Production Deployment

### 1. Prepare Environment

```bash
# Copy production env template
cp .env.prod.example .env.prod

# Generate secure secrets
echo "POSTGRES_PASSWORD=$(openssl rand -base64 24)" >> .env.prod
echo "REDIS_PASSWORD=$(openssl rand -base64 24)" >> .env.prod
echo "JWT_SECRET=$(openssl rand -base64 32)" >> .env.prod
echo "GRAFANA_PASSWORD=$(openssl rand -base64 16)" >> .env.prod

# Edit .env.prod with your values
nano .env.prod
```

### 2. Configure SSL (Recommended)

```bash
# Create SSL directory
mkdir -p infrastructure/nginx/ssl

# Option A: Let's Encrypt (production)
certbot certonly --standalone -d yourdomain.com

# Copy certificates
cp /etc/letsencrypt/live/yourdomain.com/fullchain.pem infrastructure/nginx/ssl/cert.pem
cp /etc/letsencrypt/live/yourdomain.com/privkey.pem infrastructure/nginx/ssl/key.pem

# Option B: Self-signed (testing only)
openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
  -keyout infrastructure/nginx/ssl/key.pem \
  -out infrastructure/nginx/ssl/cert.pem
```

### 3. Update Nginx Config

Edit `infrastructure/nginx/nginx.conf`:
- Uncomment the HTTPS server block
- Update `server_name` with your domain

### 4. Deploy

```bash
# Build and start
docker-compose -f docker-compose.prod.yml --env-file .env.prod up -d --build

# Check status
docker-compose -f docker-compose.prod.yml ps

# View logs
docker-compose -f docker-compose.prod.yml logs -f api
```

### 5. Verify Deployment

```bash
# Health check
curl http://localhost/health

# Check API
curl http://localhost/api/v1/health
```

## Scaling

### Horizontal Scaling (Multiple API Instances)

```yaml
# In docker-compose.prod.yml
api:
  deploy:
    replicas: 3
```

### Database Connection Pooling

Adjust `DATABASE_MAX_CONNECTIONS` based on:
- `max_connections = (num_api_replicas * pool_size) + monitoring_overhead`

## Monitoring

### Grafana Dashboard
Access at `http://localhost:3001`
- Default user: `admin`
- Default password: (from GRAFANA_PASSWORD)

### Prometheus Metrics
Access at `http://localhost:9090`

### Key Metrics to Monitor
- Request rate and latency
- Error rate (5xx responses)
- Database connection pool usage
- Redis memory usage
- Container resource usage

## Backup & Recovery

### Database Backup

```bash
# Create backup
docker exec trading_postgres pg_dump -U trading trading_engine > backup.sql

# Restore
docker exec -i trading_postgres psql -U trading trading_engine < backup.sql
```

### Automated Backups (Cron)

```bash
# Add to crontab
0 2 * * * docker exec trading_postgres pg_dump -U trading trading_engine | gzip > /backups/trading_$(date +\%Y\%m\%d).sql.gz
```

## Troubleshooting

### Container Won't Start
```bash
# Check logs
docker-compose logs [service_name]

# Check container health
docker inspect --format='{{.State.Health}}' [container_name]
```

### Database Connection Issues
```bash
# Test connection
docker exec -it trading_postgres psql -U trading -d trading_engine -c "SELECT 1"
```

### Performance Issues
1. Check Grafana dashboards for bottlenecks
2. Review container resource limits
3. Check database query performance
4. Review connection pool settings

## Security Checklist

- [ ] Strong passwords generated for all services
- [ ] SSL/TLS enabled
- [ ] Firewall configured (only expose 80/443)
- [ ] Regular security updates applied
- [ ] Monitoring alerts configured
- [ ] Backup strategy implemented
- [ ] Log retention policy defined
