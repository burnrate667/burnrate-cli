# Measurement lifecycle

Burnrate has no server and no database. All state is files in your repository and in `target/`.

## The files

| File | Written by | Committed | Purpose |
|---|---|---|---|
| `target/burnrate/<scenario>.json` | `burnrate::record` in your tests | No | One measurement per scenario |
| `.burnrate/baseline.json` | `burnrate baseline` | **Yes** | The agreed cost of every scenario |
| Markdown report | `burnrate compare --format md` | No | Pull request comment and job summary |

## The loop

```mermaid
flowchart LR
  A[Write or change a test<br/>with burnrate::record] --> B[cargo test]
  B --> C[target/burnrate/*.json]
  C --> D{baseline exists?}
  D -- no --> E[burnrate baseline<br/>commit .burnrate/baseline.json]
  D -- yes --> F[burnrate compare]
  F -- exit 0 --> G[merge]
  F -- exit 1 --> H{regression intended?}
  H -- no --> A
  H -- yes --> E
```

## Scenario states

`burnrate compare` gives each scenario one status:

| Status | Meaning | Fails the gate? |
|---|---|---|
| `ok` | In both files, every metric within its threshold | No |
| `regressed` | At least one metric grew past its threshold | **Yes** (exit 1) |
| `new` | Measured now, not in the baseline | No |
| `removed` | In the baseline, not measured now | Only with `--fail-on-missing` |

A scenario moves between states only through files:

```mermaid
stateDiagram-v2
  [*] --> new: first record
  new --> ok: burnrate baseline
  ok --> regressed: change costs more than the threshold
  regressed --> ok: fix the code
  regressed --> ok: accept it and refresh the baseline
  ok --> removed: test deleted or renamed
  removed --> [*]: refresh the baseline
```

## Refreshing the baseline

A baseline is a decision, so it changes in a reviewed commit:

* by hand: `cargo test && burnrate baseline`, then commit `.burnrate/baseline.json`;
* or with the GitHub Action's `update-baseline: true`, which opens a pull request from `main`.

Regenerate the baseline when you upgrade `soroban-sdk` or the protocol. `compare` warns when the
baseline's SDK or protocol version differs from the current measurements, and when a scenario switched
between native and Wasm registration.
