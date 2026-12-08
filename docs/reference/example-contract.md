# Example contract

`examples/token-contract` is a minimal token used to demonstrate and test Burnrate. It is not a
production token and must not hold real value.

## Storage

| Key | Storage type | Value | Written by |
|---|---|---|---|
| `DataKey::Admin` | instance | `Address` | `initialize` |
| `DataKey::Balance(Address)` | persistent | `i128` | `mint`, `transfer` |
| `DataKey::Transfers(u32)` | persistent | `i128` | `transfer`, only with the `regression` feature |

The contract does not extend TTLs; it is a measurement fixture, not a deployable token.

## Functions

| Function | Parameters | Returns | Authorization | Effect |
|---|---|---|---|---|
| `initialize` | `admin: Address` | nothing | none; panics if already initialized | stores the admin |
| `mint` | `to: Address, amount: i128` | nothing | `admin.require_auth()` | adds `amount` to `to` |
| `transfer` | `from: Address, to: Address, amount: i128` | nothing | `from.require_auth()` | moves `amount`; panics on a negative amount or insufficient balance |
| `balance` | `addr: Address` | `i128` | none | reads a balance (0 if unset) |

No events are emitted.

## Recorded scenarios

| Scenario | Test | What is measured |
|---|---|---|
| `token_mint` | `burnrate_scenarios::record_mint` | `mint(alice, 1000)` on a fresh contract |
| `token_transfer` | `burnrate_scenarios::record_transfer` | `transfer(alice, bob, 250)` after a mint |

## Features

| Feature | Effect |
|---|---|
| `regression` | `transfer` also writes four `Transfers` entries, to demonstrate the gate failing |

## Native or Wasm

The tests register the native contract unless `BURNRATE_WASM` holds the absolute path of a compiled
Wasm:

```sh
stellar contract build --locked --optimize=false --package burnrate-example-token
BURNRATE_WASM="$PWD/target/wasm32v1-none/release/burnrate_example_token.wasm" \
  cargo test --locked -p burnrate-example-token
```

CI runs both and checks that the Wasm run produced `"wasm": true` measurements.

## Deploying it

Only to testnet, and only to compare numbers: see [Testnet cross-check](../developer/testnet-check.md).
