// k6 API Black Box Tests
// Run with: k6 run tests/load/scenarios/api_blackbox.js

import http from 'k6/http';
import { check, group, fail } from 'k6';

// Black box testing - testing without knowledge of internals
export const options = {
    vus: 1,
    iterations: 1,
    thresholds: {
        checks: ['rate==1'], // All checks must pass
    },
};

const BASE_URL = __ENV.BASE_URL || 'http://localhost:8080';

export default function () {
    // ==========================================================================
    // Public Endpoints (No Auth Required)
    // ==========================================================================

    group('Public Endpoints', function () {
        // Health check
        const healthRes = http.get(`${BASE_URL}/health`);
        check(healthRes, {
            'health returns 200': (r) => r.status === 200,
            'health returns JSON': (r) => r.headers['Content-Type'].includes('application/json'),
        });

        // Root endpoint
        const rootRes = http.get(`${BASE_URL}/`);
        check(rootRes, {
            'root returns 200': (r) => r.status === 200,
        });

        // Market quote (public)
        const quoteRes = http.get(`${BASE_URL}/api/v1/market/quote/AAPL`);
        check(quoteRes, {
            'quote returns 200': (r) => r.status === 200,
            'quote has symbol': (r) => JSON.parse(r.body).symbol !== undefined,
            'quote has price': (r) => JSON.parse(r.body).last_price !== undefined,
        });
    });

    // ==========================================================================
    // Input Validation Tests
    // ==========================================================================

    group('Input Validation', function () {
        // Invalid symbol
        const invalidSymbolRes = http.get(`${BASE_URL}/api/v1/market/quote/INVALID123456789`);
        check(invalidSymbolRes, {
            'invalid symbol rejected': (r) => r.status === 400 || r.status === 404,
        });

        // Empty symbol
        const emptySymbolRes = http.get(`${BASE_URL}/api/v1/market/quote/`);
        check(emptySymbolRes, {
            'empty symbol rejected': (r) => r.status >= 400,
        });

        // SQL injection attempt
        const sqlInjectionRes = http.get(`${BASE_URL}/api/v1/market/quote/'; DROP TABLE users; --`);
        check(sqlInjectionRes, {
            'SQL injection rejected': (r) => r.status === 400 || r.status === 404,
        });
    });

    // ==========================================================================
    // Authentication Tests
    // ==========================================================================

    group('Authentication', function () {
        // Login with invalid credentials
        const invalidLoginRes = http.post(`${BASE_URL}/api/v1/auth/login`, JSON.stringify({
            email: 'nonexistent@test.com',
            password: 'WrongPassword123',
        }), {
            headers: { 'Content-Type': 'application/json' },
        });
        check(invalidLoginRes, {
            'invalid login returns 401': (r) => r.status === 401,
        });

        // Login with invalid email format
        const invalidEmailRes = http.post(`${BASE_URL}/api/v1/auth/login`, JSON.stringify({
            email: 'notanemail',
            password: 'Password123',
        }), {
            headers: { 'Content-Type': 'application/json' },
        });
        check(invalidEmailRes, {
            'invalid email format rejected': (r) => r.status === 400,
        });

        // Login with weak password
        const weakPasswordRes = http.post(`${BASE_URL}/api/v1/auth/register`, JSON.stringify({
            email: 'newuser@test.com',
            password: 'weak',
        }), {
            headers: { 'Content-Type': 'application/json' },
        });
        check(weakPasswordRes, {
            'weak password rejected': (r) => r.status === 400,
        });
    });

    // ==========================================================================
    // Protected Endpoint Tests (Without Token)
    // ==========================================================================

    group('Protected Endpoints Without Token', function () {
        const protectedEndpoints = [
            '/api/v1/orders',
            '/api/v1/portfolio',
            '/api/v1/portfolio/positions',
            '/api/v1/chat',
        ];

        for (const endpoint of protectedEndpoints) {
            const res = http.get(`${BASE_URL}${endpoint}`);
            check(res, {
                [`${endpoint} requires auth`]: (r) => r.status === 401,
            });
        }
    });

    // ==========================================================================
    // Order Validation Tests
    // ==========================================================================

    group('Order Validation (Authenticated)', function () {
        // First, login
        const loginRes = http.post(`${BASE_URL}/api/v1/auth/login`, JSON.stringify({
            email: 'test@example.com',
            password: 'TestPassword123',
        }), {
            headers: { 'Content-Type': 'application/json' },
        });

        if (loginRes.status !== 200) {
            console.log('Skipping order tests - login failed');
            return;
        }

        const token = JSON.parse(loginRes.body).access_token;
        const authHeaders = {
            'Content-Type': 'application/json',
            'Authorization': `Bearer ${token}`,
        };

        // Negative quantity
        const negativeQtyRes = http.post(`${BASE_URL}/api/v1/orders`, JSON.stringify({
            symbol: 'AAPL',
            side: 'BUY',
            quantity: '-100',
            order_type: 'MARKET',
        }), { headers: authHeaders });
        check(negativeQtyRes, {
            'negative quantity rejected': (r) => r.status === 400,
        });

        // Zero quantity
        const zeroQtyRes = http.post(`${BASE_URL}/api/v1/orders`, JSON.stringify({
            symbol: 'AAPL',
            side: 'BUY',
            quantity: '0',
            order_type: 'MARKET',
        }), { headers: authHeaders });
        check(zeroQtyRes, {
            'zero quantity rejected': (r) => r.status === 400,
        });

        // Invalid side
        const invalidSideRes = http.post(`${BASE_URL}/api/v1/orders`, JSON.stringify({
            symbol: 'AAPL',
            side: 'HOLD',
            quantity: '100',
            order_type: 'MARKET',
        }), { headers: authHeaders });
        check(invalidSideRes, {
            'invalid side rejected': (r) => r.status === 400,
        });

        // Invalid order type
        const invalidTypeRes = http.post(`${BASE_URL}/api/v1/orders`, JSON.stringify({
            symbol: 'AAPL',
            side: 'BUY',
            quantity: '100',
            order_type: 'INVALID',
        }), { headers: authHeaders });
        check(invalidTypeRes, {
            'invalid order type rejected': (r) => r.status === 400,
        });
    });

    // ==========================================================================
    // Response Format Tests
    // ==========================================================================

    group('Response Format Validation', function () {
        const quoteRes = http.get(`${BASE_URL}/api/v1/market/quote/AAPL`);

        if (quoteRes.status === 200) {
            const body = JSON.parse(quoteRes.body);
            check(quoteRes, {
                'quote has required fields': (r) => {
                    return body.symbol !== undefined &&
                        body.bid !== undefined &&
                        body.ask !== undefined &&
                        body.last_price !== undefined;
                },
                'prices are strings (decimal)': (r) => {
                    return typeof body.bid === 'string' &&
                        typeof body.ask === 'string';
                },
            });
        }
    });
}
