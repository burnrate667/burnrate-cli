#!/usr/bin/env bash
# Deploys the example token contract to Stellar TESTNET with a throwaway
# Friendbot-funded key, then prints the resources that testnet RPC
# `simulateTransaction` reports for a transfer next to Burnrate's test-mode
# measurement of the same call (compiled Wasm registered in the test).
#
# Requirements: Stellar CLI 30 or newer (soroban-sdk 30 refuses to build a
# contract with anything else), `jq`, the wasm32v1-none Rust target and
# network access. Nothing is committed and no existing key or config is used:
# the key lives in a temporary config directory that is deleted on exit.
#
#   bash scripts/testnet-check.sh
#
# Testnet only. The network name is fixed; do not point this at mainnet.
set -euo pipefail
cd "$(dirname "$0")/.."

for tool in stellar jq cargo; do
  command -v "$tool" >/dev/null || { echo "$tool is required" >&2; exit 2; }
done

network=testnet
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cfg=(--config-dir "$tmp/stellar")
target_dir="${CARGO_TARGET_DIR:-$(pwd)/target}"
wasm="$target_dir/wasm32v1-none/release/burnrate_example_token.wasm"
measure_dir="$tmp/measure"
if command -v cygpath >/dev/null; then
  wasm="$(cygpath -m "$wasm")"
  measure_dir="$(cygpath -m "$measure_dir")"
fi

cli_version="$(stellar --version | head -n1)"
cli_major="${cli_version#stellar }"
cli_major="${cli_major%%.*}"
case "$cli_major" in ''|*[!0-9]*) cli_major=0 ;; esac
if [ "$cli_major" -lt 30 ]; then
  echo "Stellar CLI 30 or newer is required (found: $(stellar --version | head -n1))" >&2
  exit 2
fi

echo "== build the example Wasm"
stellar contract build --locked --optimize=false --package burnrate-example-token
test -f "$wasm" || { echo "missing $wasm" >&2; exit 1; }

echo "== create throwaway testnet accounts (Friendbot)"
stellar keys generate "${cfg[@]}" br-admin --network "$network" --fund >/dev/null
stellar keys generate "${cfg[@]}" br-bob --network "$network" --fund >/dev/null
admin="$(stellar keys address "${cfg[@]}" br-admin)"
bob="$(stellar keys address "${cfg[@]}" br-bob)"
echo "admin $admin"

echo "== deploy"
id="$(stellar contract deploy "${cfg[@]}" --wasm "$wasm" --source br-admin --network "$network")"
echo "contract $id"

call() {
  stellar contract invoke "${cfg[@]}" --id "$id" --source br-admin --network "$network" "$@"
}
call -- initialize --admin "$admin" >/dev/null
call -- mint --to "$admin" --amount 1000 >/dev/null

echo "== simulate transfer on testnet (not sent)"
call --build-only -- transfer --from "$admin" --to "$bob" --amount 250 > "$tmp/tx.xdr"
stellar tx simulate "${cfg[@]}" --source br-admin --network "$network" < "$tmp/tx.xdr" > "$tmp/sim.xdr"
stellar tx decode < "$tmp/sim.xdr" > "$tmp/sim.json"
# Pick the Soroban transaction data wherever this CLI version puts it.
jq '[.. | objects | select(has("resource_fee") and has("resources"))][0]
    | {instructions: .resources.instructions,
       disk_read_bytes: .resources.disk_read_bytes,
       write_bytes: .resources.write_bytes,
       read_only_entries: (.resources.footprint.read_only | length),
       read_write_entries: (.resources.footprint.read_write | length),
       resource_fee: .resource_fee}' "$tmp/sim.json"

echo "== the same transfer measured by burnrate in test mode (Wasm)"
BURNRATE_DIR="$measure_dir" BURNRATE_WASM="$wasm" \
  cargo test --quiet --locked -p burnrate-example-token record_transfer >/dev/null
jq '{cpu_insns, read_entries, write_entries, read_bytes, write_bytes, resource_fee, rent_fee, wasm}' \
  "$measure_dir/token_transfer.json"

cat <<'EOF'
== done
Test mode runs the transfer with a fresh ledger and mocked auth, while testnet
verifies a real signature and reads the deployed state, so expect the numbers
to differ. Use them to sanity-check orders of magnitude, not as equal values.
EOF
