# Burnrate

[![CI](https://github.com/burnrate667/burnrate-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/burnrate667/burnrate-cli/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**A Soroban fee profiler that records CPU, memory, ledger I/O and fees per contract call inside your
tests, and fails CI when they regress.**

[Documentation](https://joseph-6.gitbook.io/burnrate-documentation/) · [GitHub Action](https://github.com/burnrate667/burnrate-action) ·
[Wave issues](docs/wave-issues.md)

## Why it matters for Stellar

Every Soroban call pays a resource fee for instructions, ledger entry reads and writes, bytes, events and
rent, and each resource has a per-transaction limit. A code change can raise those costs while every
functional test still passes. In the bundled example, four extra storage writes in `transfer` double its
CPU instructions (61,704 to 124,057) and raise its estimated resource fee from 12,541 to 29,233 stroops;
no functional test notices. Burnrate does.

The numbers are already available in `soroban-sdk` tests through `env.cost_estimate()`. Burnrate stores
them as a reviewed baseline file in your repository and compares every change against it.

## How it works

```mermaid
flowchart LR
  T[cargo test<br/>burnrate::record] --> J[target/burnrate/*.json]
  J --> B[burnrate baseline] --> F[.burnrate/baseline.json<br/>committed]
  J --> C[burnrate compare]
  F --> C
  C --> O[table / JSON / Markdown<br/>exit 1 on regression]
  O --> A[GitHub Action:<br/>PR comment, job summary]
```

| Path | Role |
|---|---|
| `crates/burnrate` | Dev-dependency used inside contract tests: `burnrate::record` |
| `crates/burnrate-core` | Result model, baseline, thresholds, comparison, rendering (no Soroban dependency) |
| `crates/burnrate-cli` | The `burnrate` binary |
| `examples/token-contract` | Sample contract with recorded scenarios and a deliberate regression |
| `scripts/testnet-check.sh` | Compares test-mode numbers with testnet `simulateTransaction` |

## Install

The crates are not on crates.io yet. Install from source (Rust 1.91 or later):

```sh
cargo install --locked --git https://github.com/burnrate667/burnrate-cli burnrate-cli
```

In your contract's `Cargo.toml`:

```toml
[dev-dependencies]
burnrate = { git = "https://github.com/burnrate667/burnrate-cli" }
soroban-sdk = { version = "30.0.0", features = ["testutils"] }
```

## 5-minute quick start

Record a scenario right after the invocation you care about:

```rust
#[test]
fn record_transfer() {
    let (env, client, alice, bob) = setup();
    client.transfer(&alice, &bob, &250);
    burnrate::record(&env, "token_transfer");
}
```

Then, from the workspace root:

```sh
cargo test                 # writes target/burnrate/token_transfer.json
burnrate baseline          # writes .burnrate/baseline.json; commit this file
# ...change the contract...
cargo test
burnrate compare           # exit code 1 if a threshold is exceeded
burnrate report            # where the cost goes
```

See the whole loop on the example contract, including the deliberate regression:

```sh
bash examples/walkthrough.sh
```

Register the compiled Wasm, not the native contract, for realistic CPU numbers; see
[the contract developer guide](docs/guides/contract-developers.md).

## CLI reference

```text
burnrate baseline [--from <dir>] [--out .burnrate/baseline.json]
burnrate compare  [--from <dir>] [--baseline .burnrate/baseline.json]
                  [--threshold cpu:+5%,fee:+10%] [--format table|json|md] [--fail-on-missing]
burnrate report   [--from <dir>] [--format table|json|md]
```

Exit codes: 0 success, 1 threshold exceeded (or missing scenario with `--fail-on-missing`), 2 usage or
file error. Metrics: `cpu`, `mem`, `read_entries`, `write_entries`, `read_bytes`, `write_bytes`,
`events_bytes`, `tx_size`, `fee`, `rent`; `*` sets a default. Full details:
[CLI](docs/reference/cli.md), [Thresholds](docs/reference/thresholds.md),
[Library API](docs/reference/library.md), [File formats](docs/reference/formats.md).

## Configuration

| Variable | Used by | Meaning |
|---|---|---|
| `BURNRATE_DIR` | library, CLI | Directory for measurement files. Use an absolute path |
| `CARGO_TARGET_DIR` | library, CLI | If set, the default is `$CARGO_TARGET_DIR/burnrate` |
| `BURNRATE_WASM` | example tests only | Compiled Wasm to register instead of the native contract |

No variable holds a secret. Test mode never opens a network connection.

## Compatibility

| Component | Version |
|---|---|
| `soroban-sdk` | 30.x (developed and tested with 30.0.0, protocol 30) |
| Rust | 1.91 or later |
| Stellar CLI (Wasm builds in CI) | 30.0.1 |

Different SDK or protocol versions give different numbers. Baselines store both and `compare` warns when
they differ; regenerate the baseline when you upgrade.

## Current limitations

- Test mode only. There is no `simulate` command for deployed contracts yet;
  `scripts/testnet-check.sh` shows testnet numbers by hand.
- All values are estimates. `soroban-sdk` 30 prices fees with a Mainnet fee snapshot from 2026-07-10 and
  a deliberately high rent rate; transaction size and the inclusion fee are not measured.
- `env.cost_estimate()` covers the last top-level invocation only.
- Not published to crates.io; no tagged release.

## Related tools

| Tool | Approach |
|---|---|
| [soroban-budget-assert](https://github.com/Tollcraft/soroban-budget-assert) | Test attribute macros with fixed limits, plus a CLI that deploys to testnet and checks simulated resources |
| [sorometer](https://github.com/sorocon-labs/sorometer) | Runs a TOML scenario file against your Wasm; budgets, baselines and Mainnet limit checks |
| [soroban-testkit](https://github.com/stellar-crucible/soroban-testkit) | Test fixtures and matchers, including budget snapshots |

Burnrate records inside the tests you already have (no second scenario file), keeps one reviewed
baseline with SDK, protocol and Wasm-mode mismatch warnings, and puts the diff in a pull request comment.

## Maintainer

| Name | GitHub |
|---|---|
| Adeniyi Eniola | [@Ennyblack](https://github.com/Ennyblack) |

## Contributing

Burnrate takes part in the [Stellar Wave](https://www.drips.network/wave/stellar) program on Drips.
Pick an issue labelled `Stellar Wave`, comment to be assigned, and read [CONTRIBUTING.md](CONTRIBUTING.md).

[![Contributors](https://contrib.rocks/image?repo=burnrate667/burnrate-cli)](https://github.com/burnrate667/burnrate-cli/graphs/contributors)

## Security

Not audited. No keys, secrets or network access are needed. Report vulnerabilities privately as described
in [SECURITY.md](SECURITY.md).

## License

Apache-2.0, see [LICENSE](LICENSE).

## Simulation Mode (Stellar RPC)

Simulate deployed contracts against a Stellar RPC endpoint without signing or submitting transactions:

```sh
burnrate simulate \
  --scenarios burnrate.yaml \
  --rpc-url "$BURNRATE_RPC_URL" \
  --network-passphrase "Test SDF Network ; September 2015" \
  --out target/burnrate
```

See [docs/guides/simulation.md](docs/guides/simulation.md) for scenario file schema and mainnet safety guard details.
