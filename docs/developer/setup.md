# Setup and architecture

This page is for people changing Burnrate itself.

## Requirements

| Tool | Version | Needed for |
|---|---|---|
| Rust | 1.91 or later, with `rustfmt` and `clippy` | everything |
| `wasm32v1-none` target | `rustup target add wasm32v1-none` | Wasm measurements and the testnet check |
| Stellar CLI | 30.0.1 (as in CI) | `stellar contract build`, testnet check |
| `jq` | any | testnet check only |

No keys, accounts or network access are needed for the normal test suite.

## Build and test

```sh
git clone https://github.com/burnrate667/burnrate-cli
cd burnrate-cli
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash examples/walkthrough.sh
```

`examples/walkthrough.sh` records the example contract, stores a baseline, checks that unchanged code
passes, rebuilds with `--features regression` and checks that `compare` exits 1. It writes only under
`target/walkthrough`.

To measure the compiled Wasm as CI does:

```sh
stellar contract build --locked --optimize=false --package burnrate-example-token
BURNRATE_WASM="$PWD/target/wasm32v1-none/release/burnrate_example_token.wasm" \
  cargo test --locked -p burnrate-example-token
```

## Workspace layout

```text
burnrate-cli/
├── crates/
│   ├── burnrate/          # dev-dependency for contract tests: record, measure
│   ├── burnrate-core/     # model, baseline, threshold, compare, render (no Soroban dependency)
│   └── burnrate-cli/      # the `burnrate` binary (clap)
├── examples/
│   ├── token-contract/    # sample contract with recorded scenarios
│   └── walkthrough.sh     # offline end-to-end gate check
├── scripts/
│   ├── create-issues.sh   # opens docs/wave-issues.md as GitHub issues (maintainer only)
│   └── testnet-check.sh   # compares test-mode numbers with testnet simulation
└── docs/                  # this documentation (GitBook)
```

## Data flow

```mermaid
flowchart LR
  T[contract tests<br/>burnrate::record] -->|env.cost_estimate| J[target/burnrate/*.json]
  J --> B[burnrate baseline] --> F[.burnrate/baseline.json]
  J --> C[burnrate compare]
  F --> C
  C --> O[table / JSON / Markdown + exit code]
  O --> A[GitHub Action:<br/>job summary, PR comment]
```

## Where Burnrate runs

Burnrate is a developer tool, not a service. Nothing is hosted:

| Piece | Runs on |
|---|---|
| `burnrate` helper crate | inside `cargo test`, on the developer's machine or the CI runner |
| `burnrate` CLI | the same machine, after the tests |
| GitHub Action | the user's GitHub Actions runner |
| Baseline | a file in the user's repository |
| Stellar RPC | only in `scripts/testnet-check.sh` and the planned `simulate` command, using an endpoint the user chooses |

## Design rules

* `burnrate-core` stays free of Soroban and network dependencies, so other tools can read the files
  cheaply.
* Test mode never opens a network connection.
* Measurement and baseline files are untrusted input: scenario names are validated on read and cleaned
  before they go into Markdown.
* Output is deterministic: scenarios are sorted, numbers come from the deterministic host meter.

## Snapshot tests

Markdown output is compared with files in `crates/burnrate-core/tests/snapshots/`. After an intended
change:

```sh
UPDATE_SNAPSHOTS=1 cargo test -p burnrate-core
git diff crates/burnrate-core/tests/snapshots
```

## Releasing

There is no release yet. The plan: tag `v0.1.0`, publish `burnrate-core`, `burnrate` and `burnrate-cli`
to crates.io in that order, and attach prebuilt binaries (see [Wave issues](../wave-issues.md)).
