# Testnet cross-check

Burnrate's numbers come from the `soroban-sdk` test environment. `scripts/testnet-check.sh` compares
them with what Stellar testnet itself reports for the same call, so you can see how far apart they are.

## What it does

1. Checks that the Stellar CLI is version 30 or newer. `soroban-sdk` 30 refuses to build a contract
   with an older CLI, and a plain `cargo build --target wasm32v1-none` fails for the same reason.
2. Builds the example contract with `stellar contract build`.
3. Creates two throwaway accounts with `stellar keys generate --fund` (Friendbot) in a temporary config
   directory. No existing key or config is read, and the directory is deleted on exit.
4. Deploys the contract to **testnet**, calls `initialize` and `mint`.
5. Builds a `transfer` transaction without sending it, runs `stellar tx simulate` on it, decodes the
   result and prints the simulated instructions, read and write bytes, footprint sizes and resource fee.
6. Runs the example's `record_transfer` test with the same Wasm (`BURNRATE_WASM`) and prints Burnrate's
   measurement next to it.

```sh
bash scripts/testnet-check.sh
```

Requirements: Stellar CLI 30+, `jq`, the `wasm32v1-none` Rust target and network access. The network
is fixed to `testnet`; never point the script at mainnet. Testnet is reset periodically, so the
deployed contract does not last.

## Why the numbers differ

| Difference | Effect |
|---|---|
| Test mode mocks auth (`mock_all_auths`); testnet verifies a real signature | Testnet CPU is higher |
| Test mode starts with an empty ledger; testnet reads deployed state and the contract code | Entry counts and read bytes differ |
| `fee()` uses the SDK's fee snapshot and a deliberately high rent rate; testnet uses live settings | Fees and rent differ |
| Simulation includes the transaction envelope | `tx_size` exists only on the network |

Use the check to confirm orders of magnitude and the direction of a change, not equal values. The gate
compares test-mode numbers with test-mode numbers, so these differences do not affect it.

## Status

The script is part of the repository but has **not yet been run end to end**: the machine used to
prepare this release had Stellar CLI 27.1.0, and the script stops with a clear message when the CLI is
older than 30 (verified). Running it with CLI 30 is a maintainer task; if `stellar tx simulate` or
`stellar tx decode` output differs from what the `jq` filter expects, adjust the filter in the script.

The planned `burnrate simulate` command ([Wave issues](../wave-issues.md)) will replace this script with
a built-in RPC client that writes normal measurement files.
