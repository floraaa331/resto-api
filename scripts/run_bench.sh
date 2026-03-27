#!/usr/bin/env bash
# run_bench.sh — Run the full benchmark suite and save results.
# Usage: ./scripts/run_bench.sh [smoke|load|stress|all]

set -euo pipefail

BASE_URL="${API_BASE_URL:-http://localhost:8080}"
RESTAURANT_SECRET="${RESTAURANT_SECRET:-restaurant-secret-key}"
RESULTS_DIR="bench-results/$(date +%Y%m%d_%H%M%S)"
TEST="${1:-all}"

mkdir -p "$RESULTS_DIR"

K6_COMMON_ARGS=(
  --env "API_BASE_URL=${BASE_URL}"
  --env "RESTAURANT_SECRET=${RESTAURANT_SECRET}"
)

run_test() {
  local name="$1"
  local script="k6/${name}.js"
  local output="${RESULTS_DIR}/${name}.json"

  echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
  echo "  Running: ${name}"
  echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

  k6 run "${K6_COMMON_ARGS[@]}" --out "json=${output}" "${script}" || true

  echo ""
  echo "  Results saved to ${output}"
}

echo "🚀  RestoAPI Benchmark Suite"
echo "   Target:  ${BASE_URL}"
echo "   Results: ${RESULTS_DIR}"
echo ""

# Verify API is up
if ! curl -sf "${BASE_URL}/health" > /dev/null; then
  echo "❌  API is not reachable at ${BASE_URL}"
  echo "   Run: docker compose up -d"
  exit 1
fi

case "$TEST" in
  smoke)  run_test "smoke_test" ;;
  load)   run_test "load_test"  ;;
  stress) run_test "stress_test" ;;
  all)
    run_test "smoke_test"
    run_test "load_test"
    run_test "stress_test"
    ;;
  *)
    echo "Usage: $0 [smoke|load|stress|all]"
    exit 1
    ;;
esac

echo ""
echo "✅  Benchmark complete. Results in ${RESULTS_DIR}/"
echo ""
echo "   To view a summary, parse the JSON output with:"
echo "   cat ${RESULTS_DIR}/*.json | jq 'select(.type==\"Point\" and .metric==\"http_req_duration\") | .data.value' | sort -n | tail -20"
