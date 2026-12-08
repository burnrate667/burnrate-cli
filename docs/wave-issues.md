# Wave issue backlog

Planned issues for Stellar Wave contributors. `scripts/create-issues.sh` turns every `## ` section
below into one GitHub issue (title = heading, body = section text, labels = the `Labels:` line).
Edit this file, not the issues, before the script has run.

Unless an issue says otherwise, the checks are:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash examples/walkthrough.sh
```

## feat(cli): simulation mode over Stellar RPC

Labels: Stellar Wave, complexity: high, type: feature

### Summary

Burnrate only measures contracts inside `soroban-sdk` tests. Teams with deployed contracts want the
numbers the network itself returns. Add `burnrate simulate`, which reads a scenario file, calls Stellar
RPC `simulateTransaction` for each invocation and writes ordinary measurement files, so `baseline`,
`compare` and `report` work unchanged.

### Acceptance Criteria

- [ ] `burnrate simulate --scenarios burnrate.yaml --rpc-url <url> --network-passphrase <p> [--out <dir>]`
- [ ] The RPC URL comes from a flag or `BURNRATE_RPC_URL` only; nothing is hard-coded.
- [ ] `resource_fee` comes from `minResourceFee`, `tx_size` from the envelope size, and the remaining
      fields from the decoded `SorobanTransactionData` resources.
- [ ] Never signs or submits. Refuses the public network passphrase unless `--allow-mainnet` is given.
- [ ] Unit tests use recorded RPC responses; an opt-in workflow job runs against testnet.
- [ ] README section and `docs/` page.

### Tech Stack

Rust, `stellar-xdr`, a JSON-RPC client (for example `reqwest` with `rustls`), `crates/burnrate-cli`.
`scripts/testnet-check.sh` shows the `stellar` CLI equivalent.

## feat(report): SVG cost breakdown per scenario

Labels: Stellar Wave, complexity: high, type: feature

### Summary

Measurement files hold a `cost_types` list (host cost type, CPU, memory), but it is only printed as one
text line. Render it as a chart a reviewer can read in a pull request.

### Acceptance Criteria

- [ ] `burnrate report --format svg --out <dir>` writes one SVG per scenario.
- [ ] Names are XML-escaped; output is byte-for-byte deterministic.
- [ ] Snapshot tests in `crates/burnrate-core/tests/`.
- [ ] A chart generated from the example contract is shown in the README.

### Tech Stack

Rust, `crates/burnrate-core/src/render.rs`. No new runtime dependency is needed.

## feat(threshold): per-scenario threshold overrides

Labels: Stellar Wave, complexity: medium, type: feature

### Summary

One threshold list applies to every scenario. A cheap getter and an expensive batch call need different
limits.

### Acceptance Criteria

- [ ] Syntax such as `token_transfer/cpu:+2%`; the most specific rule wins over `cpu:` and `*:`.
- [ ] `--threshold-file <path>` reads the same rules from a committed file.
- [ ] Unit tests for precedence and for error messages on unknown scenarios or metrics.
- [ ] CLI help and README updated.

### Tech Stack

Rust, `crates/burnrate-core/src/threshold.rs`, `compare.rs`.

## feat(baseline): record the commit in baseline metadata

Labels: Stellar Wave, complexity: medium, type: feature

### Summary

Baselines store the `soroban-sdk` version and protocol, but not the commit they were produced from, so a
reviewer cannot tell how old a baseline is.

### Acceptance Criteria

- [ ] `burnrate baseline --commit <sha>` (or `GITHUB_SHA`) stores the commit in `metadata`.
- [ ] `compare` prints the baseline commit in table and Markdown output.
- [ ] Old baselines without the field still load (schema stays 1).
- [ ] Tests for both cases.

### Tech Stack

Rust, `crates/burnrate-core/src/baseline.rs`, `render.rs`.

## feat(record): scenario guard that records on drop

Labels: Stellar Wave, complexity: medium, type: feature

### Summary

Forgetting `burnrate::record` after an invocation silently drops a scenario from the baseline.

### Acceptance Criteria

- [ ] A guard (for example `let _g = burnrate::scenario(&env, "name");`) records when dropped.
- [ ] Nothing is written while the thread is panicking (`std::thread::panicking()`).
- [ ] Tests for a normal and a panicking exit; rustdoc example.

### Tech Stack

Rust, `crates/burnrate/src/lib.rs`, `soroban-sdk` 30 `testutils`.

## ci: release binaries with checksums

Labels: Stellar Wave, complexity: medium, type: ci

### Summary

The GitHub Action compiles the CLI on every run. Prebuilt binaries make the gate take seconds.

### Acceptance Criteria

- [ ] `.github/workflows/release.yml` builds Linux x86_64, macOS arm64 and Windows x86_64 binaries on
      a `v*` tag and uploads them with a `SHA256SUMS` file.
- [ ] A test tag on a fork produces the artifacts (link the run in the pull request).

### Tech Stack

GitHub Actions, Rust cross targets.

## docs: JSON formats with a schema and examples

Labels: Stellar Wave, complexity: trivial, type: docs

### Summary

Other tools may read Burnrate's measurement, baseline and comparison JSON. The formats are only
described by the Rust structs.

### Acceptance Criteria

- [ ] `docs/formats.md` gains a JSON Schema for each format.
- [ ] A test deserializes the documented examples so the page cannot drift.

### Tech Stack

Rust, `crates/burnrate-core/src/model.rs`, `baseline.rs`, `compare.rs`.

## test(example): scenarios that emit events and extend TTL

Labels: Stellar Wave, complexity: trivial, type: test

### Summary

The example contract records `mint` and `transfer` only, so `events_bytes` is always zero in the
walkthrough.

### Acceptance Criteria

- [ ] The example emits an event on `transfer` and has a call that extends a persistent entry's TTL.
- [ ] Both are recorded scenarios; `events_bytes` and `rent` are non-zero in `burnrate report`.
- [ ] `bash examples/walkthrough.sh` still passes.

### Tech Stack

Rust, `soroban-sdk` 30, `examples/token-contract/src`.
