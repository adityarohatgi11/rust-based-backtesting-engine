// k6 Stress Test: Find Breaking Points
// Run with: k6 run tests/load/scenarios/stress_test.js

import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Counter } from 'k6/metrics';

// Custom metrics
const errorRate = new Rate('errors');
const timeouts = new Counter('timeouts');
const serverErrors = new Counter('server_errors');

// Stress test configuration - pushes to breaking point
export const options = {
    stages: [
        { duration: '1m', target: 100 },   // Ramp to 100 users
        { duration: '2m', target: 200 },   // Ramp to 200 users
        { duration: '2m', target: 500 },   // Ramp to 500 users
        { duration: '2m', target: 1000 },  // Ramp to 1000 users
        { duration: '3m', target: 1000 },  // Stay at 1000 users
        { duration: '2m', target: 0 },     // Ramp down
    ],
    thresholds: {
        http_req_duration: ['p(99)<2000'], // 99% under 2 seconds (relaxed)
        http_req_failed: ['rate<0.1'],      // Less than 10% failures allowed
    },
};

const BASE_URL = __ENV.BASE_URL || 'http://localhost:8080';

export default function () {
    // Hit various endpoints to stress the system
    const responses = http.batch([
        ['GET', `${BASE_URL}/health`, null, { tags: { type: 'health' } }],
        ['GET', `${BASE_URL}/api/v1/market/quote/AAPL`, null, { tags: { type: 'quote' } }],
        ['GET', `${BASE_URL}/api/v1/market/quote/BTC`, null, { tags: { type: 'quote' } }],
    ]);

    for (const res of responses) {
        const ok = check(res, {
            'status is not 5xx': (r) => r.status < 500,
            'response time < 2s': (r) => r.timings.duration < 2000,
        });

        if (!ok) {
            errorRate.add(1);
        }

        if (res.status >= 500) {
            serverErrors.add(1);
        }

        if (res.timings.duration >= 2000) {
            timeouts.add(1);
        }
    }

    // Minimal sleep to maximize stress
    sleep(0.1);
}

export function handleSummary(data) {
    return {
        'stdout': textSummary(data, { indent: '  ', enableColors: true }),
        'stress_test_results.json': JSON.stringify(data),
    };
}

function textSummary(data, opts) {
    return `
Stress Test Results
===================
Total Requests: ${data.metrics.http_reqs.values.count}
Failed Requests: ${data.metrics.http_req_failed.values.rate * 100}%
Avg Duration: ${data.metrics.http_req_duration.values.avg.toFixed(2)}ms
P95 Duration: ${data.metrics.http_req_duration.values['p(95)'].toFixed(2)}ms
P99 Duration: ${data.metrics.http_req_duration.values['p(99)'].toFixed(2)}ms
Max Duration: ${data.metrics.http_req_duration.values.max.toFixed(2)}ms
Server Errors: ${data.metrics.server_errors ? data.metrics.server_errors.values.count : 0}
`;
}
