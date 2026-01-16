// k6 Load Test: Normal Load Scenario
// Run with: k6 run tests/load/scenarios/normal_load.js

import http from 'k6/http';
import { check, sleep, group } from 'k6';
import { Rate, Trend } from 'k6/metrics';

// Custom metrics
const errorRate = new Rate('errors');
const quoteTrend = new Trend('quote_duration');
const orderTrend = new Trend('order_duration');

// Test configuration
export const options = {
    stages: [
        { duration: '30s', target: 10 },   // Ramp up to 10 users
        { duration: '1m', target: 50 },    // Ramp up to 50 users
        { duration: '2m', target: 50 },    // Stay at 50 users
        { duration: '30s', target: 100 },  // Ramp up to 100 users
        { duration: '2m', target: 100 },   // Stay at 100 users
        { duration: '30s', target: 0 },    // Ramp down
    ],
    thresholds: {
        http_req_duration: ['p(95)<500'],  // 95% of requests under 500ms
        http_req_failed: ['rate<0.01'],     // Less than 1% failures
        errors: ['rate<0.05'],              // Less than 5% application errors
    },
};

const BASE_URL = __ENV.BASE_URL || 'http://localhost:8080';

// Test data
let authToken = null;

export function setup() {
    // Login to get auth token
    const loginRes = http.post(`${BASE_URL}/api/v1/auth/login`, JSON.stringify({
        email: 'test@example.com',
        password: 'TestPassword123',
    }), {
        headers: { 'Content-Type': 'application/json' },
    });

    if (loginRes.status === 200) {
        return { token: JSON.parse(loginRes.body).access_token };
    }
    return { token: null };
}

export default function (data) {
    const headers = {
        'Content-Type': 'application/json',
        'Authorization': `Bearer ${data.token}`,
    };

    group('Health Checks', function () {
        const healthRes = http.get(`${BASE_URL}/health`);
        check(healthRes, {
            'health check status 200': (r) => r.status === 200,
        });
    });

    group('Market Data', function () {
        // Get quote
        const symbols = ['AAPL', 'GOOGL', 'MSFT', 'BTC', 'ETH'];
        const symbol = symbols[Math.floor(Math.random() * symbols.length)];

        const quoteStart = new Date();
        const quoteRes = http.get(`${BASE_URL}/api/v1/market/quote/${symbol}`);
        quoteTrend.add(new Date() - quoteStart);

        const quoteOk = check(quoteRes, {
            'quote status 200': (r) => r.status === 200,
            'quote has price': (r) => JSON.parse(r.body).last_price !== undefined,
        });
        errorRate.add(!quoteOk);

        sleep(0.5);

        // Get orderbook
        const orderbookRes = http.get(`${BASE_URL}/api/v1/market/orderbook/${symbol}`);
        check(orderbookRes, {
            'orderbook status 200': (r) => r.status === 200,
        });
    });

    if (data.token) {
        group('Authenticated Operations', function () {
            // Get portfolio
            const portfolioRes = http.get(`${BASE_URL}/api/v1/portfolio`, { headers });
            check(portfolioRes, {
                'portfolio status 200': (r) => r.status === 200,
            });

            sleep(0.3);

            // Get positions
            const positionsRes = http.get(`${BASE_URL}/api/v1/portfolio/positions`, { headers });
            check(positionsRes, {
                'positions status 200': (r) => r.status === 200,
            });

            sleep(0.3);

            // Get orders
            const ordersRes = http.get(`${BASE_URL}/api/v1/orders`, { headers });
            check(ordersRes, {
                'orders status 200': (r) => r.status === 200,
            });
        });

        group('Order Operations', function () {
            // Place order (10% of iterations)
            if (Math.random() < 0.1) {
                const orderStart = new Date();
                const orderRes = http.post(`${BASE_URL}/api/v1/orders`, JSON.stringify({
                    symbol: 'AAPL',
                    side: Math.random() > 0.5 ? 'BUY' : 'SELL',
                    quantity: '10',
                    order_type: 'LIMIT',
                    limit_price: (150 + Math.random() * 10).toFixed(2),
                }), { headers });
                orderTrend.add(new Date() - orderStart);

                const orderOk = check(orderRes, {
                    'order created': (r) => r.status === 200 || r.status === 201,
                });
                errorRate.add(!orderOk);
            }
        });
    }

    sleep(1 + Math.random() * 2); // Random sleep 1-3 seconds
}

export function teardown(data) {
    console.log('Load test completed');
}
