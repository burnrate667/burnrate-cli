#!/usr/bin/env bash
# Records the example contract, stores a baseline, introduces a regression and
# checks that `burnrate compare` fails. Runs offline; writes only under target/.
set -euo pipefail
cd "$(dirname "$0")/.."

work="$(pwd)/target/walkthrough"
rm -rf "$work"
mkdir -p "$work"
# On Git Bash, give cargo test processes a native Windows path.
if command -v cygpath >/dev/null; then work="$(cygpath -m "$work")"; fi

burnrate() { cargo run --quiet -p burnrate-cli -- "$@"; }

echo "== 1. record and store the baseline"
BURNRATE_DIR="$work/before" cargo test --quiet -p burnrate-example-token
burnrate baseline --from "$work/before" --out "$work/baseline.json"

echo "== 2. unchanged code passes"
burnrate compare --from "$work/before" --baseline "$work/baseline.json"

echo "== 3. a more expensive transfer fails"
BURNRATE_DIR="$work/after" cargo test --quiet -p burnrate-example-token --features regression
set +e
burnrate compare --from "$work/after" --baseline "$work/baseline.json" \
  --threshold "cpu:+5%,fee:+10%,write_bytes:+0"
status=$?
set -e
if [ "$status" -ne 1 ]; then
  echo "expected exit code 1 for the regression, got $status" >&2
  exit 1
fi
echo "== walkthrough ok: the regression was caught"
