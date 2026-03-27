/**
 * Stress test — ramps VUs to 2000 to find the system's breaking point.
 * Identifies bottlenecks: connection pool exhaustion, Redis contention, etc.
 */
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  stages: [
    { duration: '1m',  target: 500  },   // ramp to base load
    { duration: '2m',  target: 1000 },   // ramp to heavy load
    { duration: '2m',  target: 2000 },   // push to stress level
    { duration: '1m',  target: 0    },   // ramp down
  ],
  thresholds: {
    // Stress test — thresholds inform rather than fail the run
    http_req_duration: ['p(95)<1000'],
    http_req_failed:   ['rate<0.05'],    // allow up to 5% under extreme load
  },
};

const BASE_URL = __ENV.API_BASE_URL || 'http://localhost:8080';

export function setup() {
  const res = http.post(
    `${BASE_URL}/api/v1/auth/token`,
    JSON.stringify({ secret: __ENV.RESTAURANT_SECRET || 'restaurant-secret-key' }),
    { headers: { 'Content-Type': 'application/json' } }
  );
  const tablesRes = http.get(`${BASE_URL}/api/v1/tables`);
  const menuRes   = http.get(`${BASE_URL}/api/v1/menu`);

  return {
    token:     res.json('token'),
    tableIds:  tablesRes.json().map((t) => t.id),
    menuItems: menuRes.json().slice(0, 5),
  };
}

export default function (data) {
  const { token, tableIds, menuItems } = data;

  // Mostly read traffic under stress
  const r = Math.random();

  if (r < 0.5) {
    const res = http.get(`${BASE_URL}/api/v1/menu`);
    check(res, { 'menu 200': (r) => r.status === 200 });

  } else if (r < 0.8) {
    const res = http.get(`${BASE_URL}/api/v1/tables`);
    check(res, { 'tables 200': (r) => r.status === 200 });

  } else {
    if (tableIds.length === 0 || menuItems.length === 0) return;

    const tableId = tableIds[Math.floor(Math.random() * tableIds.length)];
    const item    = menuItems[Math.floor(Math.random() * menuItems.length)];

    const res = http.post(
      `${BASE_URL}/api/v1/orders`,
      JSON.stringify({
        table_id: tableId,
        items: [{
          menu_item_id:   item.id,
          name:           item.name,
          quantity:       1,
          price_at_order: parseFloat(item.price),
        }],
      }),
      { headers: { 'Content-Type': 'application/json' } }
    );
    check(res, { 'order 201': (r) => r.status === 201 });
  }

  sleep(0.05);  // minimal think time to maximize throughput
}
