# Starter Wave backlog

Each item can be opened as a GitHub issue. Unless noted, the test command is
`cargo test --workspace`.

## 1. Simulation mode over Stellar RPC (High, 200)

- **Context:** deployed contracts cannot be profiled; only test mode exists.
- **Scope:** `burnrate simulate --scenarios burnrate.yaml --rpc-url <url> --network testnet` that calls
  `simulateTransaction` and writes measurement files (`tx_size`, `resource_fee` from `minResourceFee`).
- **Hints:** new module in `crates/burnrate-cli`; decode `transactionData` with `stellar-xdr`; take the
  RPC URL from a flag or env var only; never sign or send; refuse mainnet by default.
- **Done:** tests against recorded RPC responses, an opt-in testnet job, README section.
- **Test:** `cargo test -p burnrate-cli`

## 2. SVG cost breakdown per scenario (High, 200)

- **Context:** measurement files already hold `cost_types`, shown only as a text line.
- **Scope:** `burnrate report --format svg --out <dir>`, one bar or flame style chart per scenario.
- **Hints:** `crates/burnrate-core/src/render.rs`; escape all names; deterministic output.
- **Done:** snapshot tests and a README image generated from the example.
- **Test:** `cargo test -p burnrate-core`

## 3. Per-scenario threshold overrides (Medium, 150)

- **Context:** one threshold list applies to every scenario.
- **Scope:** syntax such as `token_transfer/cpu:+2%`, plus reading thresholds from a committed file.
- **Hints:** `crates/burnrate-core/src/threshold.rs`; most specific rule wins.
- **Done:** unit tests for precedence and error messages; CLI help and README updated.
- **Test:** `cargo test -p burnrate-core threshold`

## 4. Commit hash and Wasm mode in baseline metadata (Medium, 150)

- **Context:** baselines store SDK version and protocol. They do not record the commit, and switching a
  scenario between native and Wasm registration gives misleading diffs without a warning.
- **Scope:** add `commit` (flag or env var) and warn when a scenario's `wasm` value changes.
- **Hints:** `baseline.rs`, `compare.rs`; stay backward compatible with schema 1.
- **Done:** tests for each warning.

## 5. Scenario guard that records on drop (Medium, 150)

- **Context:** forgetting `record` after an invocation silently drops a scenario.
- **Scope:** a guard or macro in `crates/burnrate` that records when it goes out of scope and does
  nothing while a test is panicking.
- **Hints:** `std::thread::panicking()`; host work after the invocation pollutes `cost_types`.
- **Done:** tests for normal and panicking exits; doc example.
- **Test:** `cargo test -p burnrate`

## 6. Release binaries with checksums (Medium, 150)

- **Context:** the action compiles the CLI on every run.
- **Scope:** tag-triggered workflow building Linux, macOS and Windows binaries plus SHA-256 sums.
- **Hints:** `.github/workflows/release.yml`.
- **Done:** a test tag on a fork produces the artifacts.

## 7. Document the JSON formats (Trivial, 100)

- **Context:** other tools may consume measurement, baseline and comparison JSON.
- **Scope:** `docs/formats.md` with a JSON Schema and one example of each.
- **Hints:** `model.rs`, `baseline.rs`, `compare.rs`.
- **Done:** a test validates that the examples deserialize.

## 8. More example scenarios (Trivial, 100)

- **Context:** the example records `mint` and `transfer` only.
- **Scope:** add an events-emitting call and a TTL extension, so `events_bytes` and `rent` are non-zero.
- **Hints:** `examples/token-contract/src`.
- **Done:** `bash examples/walkthrough.sh` passes and the README table is updated.
- **Test:** `bash examples/walkthrough.sh`
