#!/usr/bin/env bash
# seed.sh — Populate the database with extra test orders.
# The menu and tables are already seeded by migrations.
# Usage: ./scripts/seed.sh [API_BASE_URL]

set -euo pipefail

BASE_URL="${1:-http://localhost:8080}"
RESTAURANT_SECRET="${RESTAURANT_SECRET:-restaurant-secret-key}"

echo "🔑  Getting auth token…"
TOKEN=$(curl -sf -X POST "${BASE_URL}/api/v1/auth/token" \
  -H "Content-Type: application/json" \
  -d "{\"secret\": \"${RESTAURANT_SECRET}\"}" | jq -r '.token')

if [[ -z "$TOKEN" || "$TOKEN" == "null" ]]; then
  echo "❌  Failed to obtain token. Is the API running at ${BASE_URL}?"
  exit 1
fi

AUTH="-H \"Authorization: Bearer ${TOKEN}\""

echo "📋  Fetching tables and menu…"
TABLES=$(curl -sf "${BASE_URL}/api/v1/tables")
MENU=$(curl -sf "${BASE_URL}/api/v1/menu")

TABLE_IDS=($(echo "$TABLES" | jq -r '.[].id'))
ITEM_IDS=($(echo "$MENU"   | jq -r '.[0:5][].id'))
ITEM_NAMES=($(echo "$MENU" | jq -r '.[0:5][].name' | sed 's/ /_/g'))
ITEM_PRICES=($(echo "$MENU" | jq -r '.[0:5][].price'))

echo "🍽️  Creating 50 test orders…"
for i in $(seq 1 50); do
  TABLE_ID="${TABLE_IDS[$((RANDOM % ${#TABLE_IDS[@]}))]}"
  ITEM_IDX=$((RANDOM % ${#ITEM_IDS[@]}))
  ITEM_ID="${ITEM_IDS[$ITEM_IDX]}"
  ITEM_NAME="${ITEM_NAMES[$ITEM_IDX]//_/ }"
  ITEM_PRICE="${ITEM_PRICES[$ITEM_IDX]}"
  QTY=$((RANDOM % 3 + 1))

  curl -sf -X POST "${BASE_URL}/api/v1/orders" \
    -H "Content-Type: application/json" \
    -d "{
      \"table_id\": \"${TABLE_ID}\",
      \"items\": [{
        \"menu_item_id\": \"${ITEM_ID}\",
        \"name\": \"${ITEM_NAME}\",
        \"quantity\": ${QTY},
        \"price_at_order\": ${ITEM_PRICE}
      }]
    }" > /dev/null

  echo -n "."
done

echo ""
echo "✅  Seeded 50 orders."
echo ""
echo "📊  Current analytics summary:"
curl -sf "${BASE_URL}/api/v1/analytics/summary" \
  -H "Authorization: Bearer ${TOKEN}" | jq .
