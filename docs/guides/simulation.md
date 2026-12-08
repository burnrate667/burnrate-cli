# Simulation Mode (`burnrate simulate`)

Measure deployed Soroban contracts directly via Stellar RPC `simulateTransaction` without signing or submitting any transaction.

## Usage

```sh
burnrate simulate \
  --scenarios burnrate.yaml \
  --rpc-url "$BURNRATE_RPC_URL" \
  --network-passphrase "Test SDF Network ; September 2015" \
  --out target/burnrate
```

- `--rpc-url` (or `BURNRATE_RPC_URL`) is required; Burnrate never hard-codes an RPC endpoint.
- Public mainnet (`Public Global Stellar Network ; September 2015`) is refused unless `--allow-mainnet` is passed.
- Output files are standard Burnrate measurement JSON files compatible with `burnrate baseline`, `burnrate compare`, and `burnrate report`.

## Scenario File Format (`burnrate.yaml`)

```yaml
scenarios:
  - name: token_transfer
    tx_xdr: "AAAAAgAAA..."
```
