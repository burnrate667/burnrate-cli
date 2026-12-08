# How Soroban fees work

This page explains the part of Stellar's fee model that Burnrate measures. The source is the Stellar
documentation page
[Fees, Resource Limits, and Metering](https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering).

## Two fees per contract call

Every Stellar transaction that calls a smart contract pays:

```text
transaction fee = resource fee + inclusion fee
```

* The **inclusion fee** is a bid to get into a ledger. It is at least 100 stroops per operation
  (1 stroop = 0.0000001 XLM) and rises only when the network is busy (surge pricing). It does not depend
  on your contract code, so Burnrate does not measure it.
* The **resource fee** pays for what the call consumes. It depends directly on your contract code. This
  is what Burnrate tracks.

## What the resource fee is made of

| Resource | Burnrate metric | Notes |
|---|---|---|
| CPU instructions | `cpu` | Metered by the host, including Wasm execution (`WasmInsnExec`) |
| Ledger entry reads and writes | `read_entries`, `write_entries` | Each storage key touched |
| Bytes read from and written to the ledger | `read_bytes`, `write_bytes` | |
| Events and return value size | `events_bytes` | Burnrate records the events part |
| Transaction size | `tx_size` | Not available in test mode |
| Ledger space rent | `rent` | TTL extensions and entry growth |
| Memory | `mem` | Limited per transaction but **not charged** |

The resource fee splits into a non-refundable part (CPU, read bytes, write bytes, transaction size) and a
refundable part (rent, events, return value). Burnrate reports rent separately as `rent` and the rest as
`fee`, both in stroops.

## Limits

Every resource above has a per-transaction limit set by validator vote. A call that exceeds a limit
fails, whatever fee it offers. Current values are on the Stellar Lab "Resource Limits & Fees" page. A
contract that grows a little with every change can cross a limit long after the change that caused it,
which is why Burnrate compares every change with a committed baseline.

## Metering is deterministic

The host prices each operation with a calibrated cost model per **cost type** (for example
`ComputeSha256Hash` or `WasmInsnExec`). The same call on the same state and the same cost parameters
always gives the same numbers. This is what makes a strict CI gate possible: if the numbers change, the
code, the SDK or the state changed.

## Where Burnrate's numbers come from

In test mode Burnrate reads `env.cost_estimate()` from `soroban-sdk` after the call you name:

* `resources()` gives instructions, memory, entries, bytes and event size;
* `fee()` gives the resource fee and rent. In `soroban-sdk` 30 it uses a snapshot of Stellar Mainnet
  fee rates taken 2026-07-10, except the storage rent rate, which the SDK deliberately overestimates;
* `budget()` gives the per-cost-type CPU and memory breakdown. It meters all host work since the call
  started, test harness work included, so its total can exceed `cpu`. Read it as shares.

These are **estimates**. Network fee rates change by validator vote, and the test ledger starts empty.
Use Burnrate to see how a change moves the numbers, and RPC `simulateTransaction` (see
[Testnet cross-check](../developer/testnet-check.md)) to price a real transaction.
