/**
 * Load test — simulates restaurant peak-hour traffic.
 *
 * Traffic mix:
 *   40% — GET /menu            (customers browsing, cached)
 *   30% — POST /orders         (placing orders)
 *   20% — GET /orders/:id      (checking order status)
 *   10% — GET /analytics/summary (manager dashboard)
 */
import http from 'k6/http';
import { check, group, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

export const options = {
  stages: [
    { duration: '30s', target: 100  },  // warm-up
    { duration: '2m',  target: 500  },  // ramp to main load
    { duration: '1m',  target: 1000 },  // peak
    { duration: '30s', target: 500  },  // ramp down
    { duration: '30s', target: 0    },  // cool-down
  ],
  thresholds: {
    http_req_duration: ['p(95)<200', 'p(99)<500'],  // p95 < 200ms, p99 < 500ms
    http_req_failed:   ['rate<0.01'],               // < 1% error rate
    http_reqs:         ['rate>500'],                // > 500 RPS sustained
    order_creation_duration: ['p(95)<300'],
  },
};

const orderCreationDuration = new Trend('order_creation_duration', true);
const BASE_URL = __ENV.API_BASE_URL || 'http://localhost:8080';

// ── Shared state ─────────────────────────────────────────────────────────────
let authToken = '';
let tableIds  = [];
let menuItems = [];
const createdOrderIds = [];

export function setup() {
  // Get auth token
  const tokenRes = http.post(
    `${BASE_URL}/api/v1/auth/token`,
    JSON.stringify({ secret: __ENV.RESTAURANT_SECRET || 'restaurant-secret-key' }),
    { headers: { 'Content-Type': 'application/json' } }
  );
  const token = tokenRes.json('token');

  // Fetch tables
  const tablesRes = http.get(`${BASE_URL}/api/v1/tables`);
  const tables = tablesRes.json();

  // Fetch menu
  const menuRes = http.get(`${BASE_URL}/api/v1/menu`);
  const menu = menuRes.json();

  return {
    token,
    tableIds: tables.map((t) => t.id),
    menuItems: menu.slice(0, 10),  // use first 10 items for order creation
  };
}

export default function (data) {
  const { token, tableIds, menuItems } = data;

  const authHeaders = {
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${token}`,
    },
  };

  const rand = Math.random();

  if (rand < 0.40) {
    // ── 40%: Browse menu ─────────────────────────────────────────────────────
    group('browse_menu', () => {
      const res = http.get(`${BASE_URL}/api/v1/menu`);
      check(res, {
        'menu 200':         (r) => r.status === 200,
        'menu not empty':   (r) => r.json().length > 0,
      });
    });

  } else if (rand < 0.70) {
    // ── 30%: Place an order ───────────────────────────────────────────────────
    group('create_order', () => {
      if (tableIds.length === 0 || menuItems.length === 0) return;

      const tableId = tableIds[Math.floor(Math.random() * tableIds.length)];
      const item    = menuItems[Math.floor(Math.random() * menuItems.length)];

      const start = Date.now();
      const res = http.post(
        `${BASE_URL}/api/v1/orders`,
        JSON.stringify({
          table_id: tableId,
          items: [{
            menu_item_id:   item.id,
            name:           item.name,
            quantity:       Math.ceil(Math.random() * 3),
            price_at_order: parseFloat(item.price),
          }],
          notes: null,
        }),
        { headers: { 'Content-Type': 'application/json' } }
      );

      orderCreationDuration.add(Date.now() - start);

      const ok = check(res, { 'order created 201': (r) => r.status === 201 });
      if (ok) {
        createdOrderIds.push(res.json('id'));
      }
    });

  } else if (rand < 0.90) {
    // ── 20%: Check order status ───────────────────────────────────────────────
    group('get_order', () => {
      // List orders and pick one
      const listRes = http.get(`${BASE_URL}/api/v1/orders?page=1&limit=10`);
      if (listRes.status !== 200) return;

      const orders = listRes.json('data');
      if (!orders || orders.length === 0) return;

      const order = orders[Math.floor(Math.random() * orders.length)];
      const res = http.get(`${BASE_URL}/api/v1/orders/${order.id}`);
      check(res, { 'get order 200': (r) => r.status === 200 });
    });

  } else {
    // ── 10%: Analytics dashboard ─────────────────────────────────────────────
    group('analytics', () => {
      const res = http.get(`${BASE_URL}/api/v1/analytics/summary`, authHeaders);
      check(res, {
        'analytics 200':       (r) => r.status === 200,
        'has total_revenue':   (r) => r.json('total_revenue') !== undefined,
      });
    });
  }

  sleep(Math.random() * 0.5 + 0.1);  // 100–600ms think time
}
