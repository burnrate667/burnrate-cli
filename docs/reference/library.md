# Library API

Two crates are meant for use by other projects. Full rustdoc: `cargo doc --open -p burnrate -p burnrate-core`.

## `burnrate` (dev-dependency of your contract)

Depends on `soroban-sdk` 30 with `testutils`. Use it only in tests.

| Function | Returns | Purpose |
|---|---|---|
| `burnrate::record(&env, name)` | `Measurement` | Measure the last top-level invocation and write `<name>.json` to `output_dir()` |
| `burnrate::record_to(&env, name, dir)` | `Measurement` | Same, with an explicit directory |
| `burnrate::measure(&env, name)` | `Measurement` | Measure without writing a file |
| `burnrate::output_dir()` | `PathBuf` | `$BURNRATE_DIR`, else `$CARGO_TARGET_DIR/burnrate`, else `target/burnrate` next to the nearest `Cargo.lock` |

All three measuring functions panic when the name is invalid (allowed: 1 to 100 of `A-Z a-z 0-9 - _ .`)
or when the file cannot be written. Panicking is the right behaviour inside a test.

### What is measured

| Field | Source in `env.cost_estimate()` |
|---|---|
| `cpu_insns` | `resources().instructions` |
| `mem_bytes` | `resources().mem_bytes` |
| `read_entries` | `resources().memory_read_entries + disk_read_entries` |
| `write_entries` | `resources().write_entries` |
| `read_bytes` | `resources().disk_read_bytes` |
| `write_bytes` | `resources().write_bytes` |
| `events_bytes` | `resources().contract_events_size_bytes` |
| `resource_fee` | `fee().total - rent` |
| `rent_fee` | `fee().persistent_entry_rent + fee().temporary_entry_rent` |
| `cost_types` | every non-zero tracker in `budget()`, sorted by CPU. The budget also meters test harness work, so the CPU total can exceed `cpu_insns` |
| `wasm` | whether the `WasmInsnExec` cost type was charged |
| `sdk_version` | the `soroban-sdk` 30.x version in your `Cargo.lock` |
| `protocol` | `env.ledger().get().protocol_version` |

Call `record` immediately after the invocation. Host work done in between (for example reading storage
through the test client) is added to the cost type breakdown.

## `burnrate-core` (no Soroban dependency)

Use it to read or produce Burnrate files from other tools.

| Item | Purpose |
|---|---|
| `Measurement`, `CostType` | One measurement file |
| `model::read_dir(dir)` | Read every `*.json` in a directory, sorted, rejecting duplicate or invalid scenario names |
| `Baseline::new`, `Baseline::read`, `Baseline::write` | The baseline file |
| `Thresholds::parse(str)` | Parse a threshold list |
| `compare(&baseline, &current, &thresholds)` | Returns a `Comparison` with a `ScenarioDiff` per scenario |
| `render::report`, `render::comparison` | Table, JSON or Markdown output |

Errors are one `burnrate_core::Error` enum; its `Display` text is what the CLI prints.
