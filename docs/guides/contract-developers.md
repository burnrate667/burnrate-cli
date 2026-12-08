# Guide: contract developers

You write a Soroban contract in Rust and already have `soroban-sdk` tests. This guide adds cost tracking
to them in about five minutes.

## 1. Install the CLI

The crates are not on crates.io yet. Build from source (Rust 1.91 or later):

```sh
cargo install --locked --git https://github.com/burnrate667/burnrate-cli burnrate-cli
burnrate --version
```

## 2. Add the helper crate

In the contract's `Cargo.toml`:

```toml
[dev-dependencies]
soroban-sdk = { version = "30.0.0", features = ["testutils"] }
burnrate = { git = "https://github.com/burnrate667/burnrate-cli" }
```

Burnrate is built against `soroban-sdk` 30. A contract on another major version will not compile
with it.

## 3. Record scenarios

Call `burnrate::record` **immediately after** the call you want to measure. It measures the last
top-level invocation only.

```rust
#[test]
fn record_transfer() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Token, ());
    let client = TokenClient::new(&env, &id);
    // ...set up balances...
    client.transfer(&alice, &bob, &250);
    burnrate::record(&env, "token_transfer");
}
```

Rules for scenario names: 1 to 100 characters from `A-Z a-z 0-9 - _ .`, unique across the workspace
(each name is one file).

## 4. Measure Wasm, not native code

`env.register(Token, ())` runs the contract as native Rust. That skips VM instantiation and Wasm
execution, so CPU numbers are far lower than on the network. For realistic numbers, register the
compiled Wasm. Build it with Stellar CLI 30 or newer: `soroban-sdk` 30 refuses to build a contract
with an older CLI or with plain `cargo build`.

```sh
stellar contract build
```

```rust
let wasm = std::fs::read("target/wasm32v1-none/release/my_contract.wasm").unwrap();
let id = env.register(wasm.as_slice(), ());
```

Each measurement records `"wasm": true` or `false`, and `compare` warns if a scenario switched mode.
The [example contract](../reference/example-contract.md) shows a test that uses Wasm when
`BURNRATE_WASM` is set and native code otherwise.

## 5. Store the baseline

```sh
cargo test
burnrate baseline          # writes .burnrate/baseline.json
git add .burnrate/baseline.json
git commit -m "chore: add burnrate baseline"
```

Run `burnrate` from the workspace root: by default it reads `target/burnrate`.

## 6. Check a change

```sh
cargo test
burnrate compare
```

Exit code 0 means every scenario is within its thresholds, 1 means at least one regressed, 2 means an
error (missing files, bad threshold). See [Thresholds](../reference/thresholds.md) to tune the limits.

## 7. Inspect where the cost goes

```sh
burnrate report
```

lists each scenario, the most expensive scenarios per metric and the host cost types that use the most
CPU. If `WasmInsnExec` dominates, the contract code itself is the cost; if `VmInstantiation` or
`ParseWasm*` dominate, Wasm size is the cost.

## Common problems

| Symptom | Cause | Fix |
|---|---|---|
| `no measurement files (*.json) found` | Tests wrote elsewhere, or did not call `record` | Run from the workspace root, or pass `--from` / set `BURNRATE_DIR` to an absolute path |
| `scenario '...' appears in more than one measurement file` | Two tests use the same name | Rename one |
| Old scenarios still listed | Stale files in `target/burnrate` | Delete the directory before `cargo test` |
| `soroban-sdk version differs` warning | SDK upgraded since the baseline | Regenerate the baseline in the upgrade commit |
| `panicked ... invalid scenario name` | Name has spaces or `/` | Use only `A-Z a-z 0-9 - _ .` |
