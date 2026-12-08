# Limitations and roadmap

## What works today

* Recording `env.cost_estimate()` per named scenario inside `soroban-sdk` 30 tests, native or Wasm.
* `baseline`, `compare` and `report` with table, JSON and Markdown output and exit codes 0/1/2.
* Threshold grammar with percent and absolute limits and a `*` default.
* Warnings when the SDK version, protocol or native/Wasm mode differs from the baseline.
* A GitHub Action with a job summary, a sticky pull request comment and an optional baseline pull request.
* An example contract whose deliberate regression is caught in CI.

## Limitations

* **Test mode only.** There is no `simulate` command for deployed contracts. `scripts/testnet-check.sh`
  shows the network numbers by hand.
* **Estimates.** `fee()` uses a fee configuration bundled with `soroban-sdk`, not live network rates. The
  test ledger starts empty and auth is usually mocked, so signature verification is not in the numbers.
* **Last invocation only.** `env.cost_estimate()` covers the last top-level call; one scenario is one call.
* **No transaction size.** `tx_size` is empty in test mode, and the inclusion fee is never measured.
* **One SDK major.** The helper crate is built against `soroban-sdk` 30.
* **Not published.** No crates.io release, no tagged release, no prebuilt binaries. The action compiles
  the CLI on each run.
* **Action repository name.** It is still `ballast-action`, a name that belongs to another project.

## Related tools

Other projects cover neighbouring ground. Choose the one that fits:

| Tool | Approach |
|---|---|
| [soroban-budget-assert](https://github.com/Tollcraft/soroban-budget-assert) | Test attribute macros with fixed limits, plus a CLI that deploys to testnet and reports simulated resources |
| [sorometer](https://github.com/sorocon-labs/sorometer) | Runs a TOML scenario file against your Wasm in the SDK host; budgets, baselines and Mainnet limit checks |
| [soroban-testkit](https://github.com/stellar-crucible/soroban-testkit) | Test fixtures and matchers, including budget snapshots |

Burnrate's approach: record inside the tests you already have, keep one reviewed baseline file, and gate
pull requests with a comment that shows the change.

## Roadmap

The planned work is written as issues in [Wave issues](../wave-issues.md): simulation mode over RPC, an
SVG cost breakdown, per-scenario thresholds, commit metadata in baselines, a record-on-drop guard,
release binaries, JSON schemas and more example scenarios.
