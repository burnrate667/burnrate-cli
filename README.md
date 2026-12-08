# Burnrate

A Soroban fee profiler that records CPU, memory, ledger I/O and fees per call, and fails CI when they
regress.

## Why it matters for Stellar

Every Soroban call pays for instructions, ledger entry reads and writes, bytes, events and rent. A code
change can raise those costs while every functional test still passes. The numbers are already available
in `soroban-sdk` tests through `env.cost_estimate()`; Burnrate stores them as a baseline in your
repository and compares every change against it.

Tools for budget assertions and cost linting (for example `soroban-budget-assert` and
`soroban-cost-linter`) solve neighbouring problems. Burnrate focuses on committed baselines, regression
gates in CI and readable reports.

## What is in this repository

| Path | Role |
|---|---|
| `crates/burnrate` | Dev-dependency used inside contract tests: `burnrate::record` |
| `crates/burnrate-core` | Result model, baseline, thresholds, comparison, rendering |
| `crates/burnrate-cli` | The `burnrate` binary |
| `examples/token-contract` | Sample contract with recorded scenarios |

The GitHub Action lives in
[`burnrate667/ballast-action`](https://github.com/burnrate667/ballast-action).

## Install

The crates are not published to crates.io yet. Install from source:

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

Then:

```sh
cargo test                 # writes target/burnrate/token_transfer.json
burnrate baseline          # writes .burnrate/baseline.json; commit this file
# ...change the contract...
cargo test
burnrate compare           # exit code 1 if a threshold is exceeded
```

To see the whole loop on the example contract, including a deliberate regression:

```sh
bash examples/walkthrough.sh
```

## CLI reference

```text
burnrate baseline [--from <dir>] [--out .burnrate/baseline.json]
burnrate compare  [--from <dir>] [--baseline .burnrate/baseline.json]
                  [--threshold cpu:+5%,fee:+10%] [--format table|json|md] [--fail-on-missing]
burnrate report   [--from <dir>] [--format table|json|md]
```

| Exit code | Meaning |
|---|---|
| 0 | Success; no threshold exceeded |
| 1 | A threshold was exceeded (or a scenario is missing, with `--fail-on-missing`) |
| 2 | Usage or file error |

`report` lists every metric, the most expensive scenarios per metric and the largest host cost types by
CPU instructions.

### Thresholds

A comma separated list of `metric:limit`.

| Limit | Meaning |
|---|---|
| `+5%` | May grow by at most 5 percent. Any growth from zero fails. |
| `+100` | May grow by at most 100 units. |
| `+0` | May not grow. |

Metrics: `cpu`, `mem`, `read_entries`, `write_entries`, `read_bytes`, `write_bytes`,
`events_bytes`, `tx_size`, `fee`, `rent`. `*` sets a limit for metrics not listed. Metrics without a
limit are shown but never fail. Decreases never fail. The default is `cpu:+5%,fee:+10%`.

`fee` is the estimated resource fee **without** rent; `rent` is separate. Both are in stroops.
`tx_size` is empty in test mode.

## Library API

| Function | Purpose |
|---|---|
| `burnrate::record(&env, name)` | Measure the last top-level invocation and write `<name>.json` |
| `burnrate::record_to(&env, name, dir)` | Same, with an explicit directory |
| `burnrate::measure(&env, name)` | Measure without writing |
| `burnrate::output_dir()` | Where `record` writes |

Scenario names are 1 to 100 characters from `A-Z a-z 0-9 - _ .` and must be unique across the
workspace, because each name is one file.

## Configuration

| Variable | Used by | Meaning |
|---|---|---|
| `BURNRATE_DIR` | library, CLI | Directory for measurement files. Use an absolute path. |
| `CARGO_TARGET_DIR` | library, CLI | If set, the default is `$CARGO_TARGET_DIR/burnrate` |
| `BURNRATE_WASM` | example tests only | Compiled Wasm to register instead of the native contract |

Without these, the library writes to `target/burnrate` next to the nearest `Cargo.lock`, and the CLI
reads `target/burnrate` under the current directory, so run the CLI from the workspace root.
Delete old measurement files after renaming scenarios (`cargo clean` also does it).

## Measuring Wasm costs

A contract registered natively (`env.register(Token, ())`) skips VM instantiation and Wasm execution, so
its numbers are much lower than on the network. Use Stellar CLI 30.0.1 or newer to build the Wasm, then register it:

```sh
stellar contract build --locked --package burnrate-example-token
```

```rust
let wasm = std::fs::read(path_to_wasm).unwrap();
let id = env.register(wasm.as_slice(), ());
```

Each measurement records `wasm: true|false`. Do not compare a native baseline with Wasm measurements.

## Compatibility

| Component | Version |
|---|---|
| `soroban-sdk` | 30.x (developed with 30.0.0) |
| Rust | 1.91 or later |

Different SDK or protocol versions give different numbers. Baselines store both and `compare` warns when
they differ; regenerate the baseline when you upgrade.

## Current limitations

- Test mode only. There is no `simulate` command for deployed contracts yet.
- All values are estimates from the test environment. `fee()` uses a fee snapshot built into the SDK,
  not live network settings, and ignores transaction size.
- `env.cost_estimate()` covers the last top-level invocation only.
- Not published to crates.io; no tagged release.
- Nothing here talks to testnet, so there is no testnet example.

## Security

No keys, secrets or network access are needed. See [SECURITY.md](SECURITY.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ISSUES.md](docs/ISSUES.md).

## License

Apache-2.0, see [LICENSE](LICENSE).
