# Worked example: the numbers

Every number on this page was produced by `bash examples/walkthrough.sh` with `soroban-sdk` 30.0.0
(protocol 30) on 2026-12-08, with the example contract registered natively. Re-run the script to
reproduce them; the host meter is deterministic.

## The baseline

| Scenario | cpu | mem | read_entries | write_entries | write_bytes | fee (stroops) | rent (stroops) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `token_mint` | 38,319 | 5,944 | 4 | 2 | 216 | 8,338 | 2,202,439 |
| `token_transfer` | 61,704 | 9,557 | 5 | 3 | 360 | 12,541 | 2,202,439 |

## The regression

The example's `regression` feature makes `transfer` write four extra storage entries, the kind of change
that passes every functional test. `burnrate compare` with `cpu:+5%,fee:+10%,write_bytes:+0` reports:

| Metric | Baseline | After | Change | Limit | Result |
|---|---:|---:|---:|---|---|
| `cpu` | 61,704 | 124,057 | +101.1% | `+5%` | **fail** |
| `write_entries` | 3 | 7 | +133.3% | none | shown only |
| `write_bytes` | 360 | 824 | +464 | `+0` | **fail** |
| `fee` | 12,541 | 29,233 | +133.1% | `+10%` | **fail** |
| `rent` | 2,202,439 | 2,230,929 | +1.3% | none | shown only |

The command exits 1 and the job fails.

## What it costs

1 XLM = 10,000,000 stroops. Using the resource fee estimate above:

| | Before | After |
|---|---:|---:|
| Resource fee per transfer (excluding rent) | 12,541 stroops (0.0012541 XLM) | 29,233 stroops (0.0029233 XLM) |
| Plus minimum inclusion fee | 100 stroops | 100 stroops |
| For 1,000,000 transfers | 1,264.1 XLM | 2,933.3 XLM |

The change costs users about **1,669 XLM more per million transfers**, before rent. The new entries also
need rent to stay live, and every extra write makes the call conflict with more transactions under
parallel execution.

## How to read these numbers

* **Native registration under-counts.** These runs register the contract natively, so VM instantiation
  and Wasm execution are missing. A Wasm run (`BURNRATE_WASM`, see the
  [Testnet cross-check](../developer/testnet-check.md)) gives much higher CPU numbers. Compare like with
  like.
* **Fee rates are a snapshot.** `soroban-sdk` 30 computes fees from a Stellar Mainnet fee snapshot taken
  2026-07-10, except the storage rent rate, which the SDK deliberately overestimates. That is why `rent`
  is large here. Use the numbers to compare versions of your code, and RPC `simulateTransaction` to price
  a real transaction.
* **The test ledger starts empty.** Rent and write costs depend on what already exists on the ledger.
