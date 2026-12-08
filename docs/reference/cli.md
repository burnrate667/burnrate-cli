# CLI reference

```text
burnrate <COMMAND> [OPTIONS]
burnrate --version
burnrate <COMMAND> --help
```

All commands read measurement files written by `burnrate::record`. When `--from` is not given they use
`$BURNRATE_DIR`, then `$CARGO_TARGET_DIR/burnrate`, then `target/burnrate` in the current directory.

## `burnrate baseline`

Stores the current measurements as the baseline.

| Option | Default | Meaning |
|---|---|---|
| `--from <dir>` | see above | Directory with measurement files |
| `--out <file>` | `.burnrate/baseline.json` | Baseline file to write (parent directories are created) |

Host cost type detail is dropped from the baseline to keep its diff short.

## `burnrate compare`

Compares current measurements with the baseline and applies thresholds.

| Option | Default | Meaning |
|---|---|---|
| `--from <dir>` | see above | Current measurements |
| `--baseline <file>` | `.burnrate/baseline.json` | Committed baseline |
| `--threshold <list>` | `cpu:+5%,fee:+10%` | See [Thresholds](thresholds.md) |
| `--format <f>` | `table` | `table`, `json` or `md` |
| `--fail-on-missing` | off | Also exit 1 when a baseline scenario was not measured |

## `burnrate report`

Prints every measured metric, the three most expensive scenarios per metric and the five host cost
types with the most CPU per scenario.

| Option | Default | Meaning |
|---|---|---|
| `--from <dir>` | see above | Directory with measurement files |
| `--format <f>` | `table` | `table`, `json` or `md` |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success; no threshold exceeded |
| 1 | A threshold was exceeded, or a scenario is missing with `--fail-on-missing` |
| 2 | Usage or file error (no measurements, bad JSON, bad threshold, unsupported baseline schema) |

## Environment variables

| Variable | Used by | Meaning |
|---|---|---|
| `BURNRATE_DIR` | library and CLI | Measurement directory. Use an absolute path: tests run with the crate directory as working directory |
| `CARGO_TARGET_DIR` | library and CLI | When set, the default directory is `$CARGO_TARGET_DIR/burnrate` |
| `BURNRATE_WASM` | example tests only | Path of a compiled Wasm to register instead of the native contract |

No variable holds a secret. Test mode never opens a network connection.

## Not implemented yet

`burnrate simulate` (measuring deployed contracts through RPC `simulateTransaction`) is planned; see
[Wave issues](../wave-issues.md).
