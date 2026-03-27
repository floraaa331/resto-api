/**
 * Smoke test — 10 VU, 30 seconds.
 * Validates the API is up and the core endpoints respond correctly
 * before running heavier load tests.
 */
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  vus: 10,
  duration: '30s',
  thresholds: {
    http_req_failed:   ['rate<0.01'],        // < 1% errors
    http_req_duration: ['p(95)<500'],        // 95th percentile < 500ms
  },
};

const BASE_URL = __ENV.API_BASE_URL || 'http://localhost:8080';

function getToken() {
  const res = http.post(
    `${BASE_URL}/api/v1/auth/token`,
    JSON.stringify({ secret: __ENV.RESTAURANT_SECRET || 'restaurant-secret-key' }),
    { headers: { 'Content-Type': 'application/json' } }
  );
  check(res, { 'token issued': (r) => r.status === 200 });
  return res.json('token');
}

export function setup() {
  return { token: getToken() };
}

export default function (data) {
  const authHeaders = {
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${data.token}`,
    },
  };

  // Health check
  const health = http.get(`${BASE_URL}/health`);
  check(health, {
    'health status 200': (r) => r.status === 200,
    'health body ok':    (r) => r.json('status') === 'ok',
  });

  // Ready check
  const ready = http.get(`${BASE_URL}/ready`);
  check(ready, { 'ready status 200': (r) => r.status === 200 });

  // List menu (cached)
  const menu = http.get(`${BASE_URL}/api/v1/menu`);
  check(menu, {
    'menu status 200':    (r) => r.status === 200,
    'menu is array':      (r) => Array.isArray(r.json()),
    'menu has items':     (r) => r.json().length > 0,
  });

  // List tables
  const tables = http.get(`${BASE_URL}/api/v1/tables`);
  check(tables, {
    'tables status 200': (r) => r.status === 200,
    'tables is array':   (r) => Array.isArray(r.json()),
  });

  sleep(1);
}
