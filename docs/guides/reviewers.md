# Guide: reviewers and auditors

You review pull requests or audit a contract and want to know what a change does to the cost of each
call, without running anything.

## Reading the pull request comment

The Burnrate Action posts one comment and updates it on every push. It starts with the scenarios that
exceeded a threshold:

```text
### Burnrate fee report

**1 scenario(s) exceeded their thresholds.**

- `token_transfer`
  - cpu: 200,000 -> 260,000 (+60,000, +30.0%; limit +5%)
```

followed by a collapsed table of every scenario and metric. A `!` marks a value over its threshold.
Warnings (SDK or protocol mismatch, native versus Wasm) appear at the end; treat any warning as "these
numbers are not comparable" until the baseline is regenerated.

## Questions to ask

| What you see | Ask |
|---|---|
| `write_entries` or `write_bytes` grew | Does the call now write a new key, or a bigger value? Is it in instance storage (every call to the contract then conflicts in parallel execution)? |
| `read_entries` grew | Is a new key read on every call that could be cached or passed in? |
| `cpu` grew a lot, `write_*` did not | A loop or host function (hashing, signature checks) was added. `burnrate report` shows which cost type grew. |
| `rent` grew | A new persistent entry or a larger one. Who pays to keep it alive? |
| `events_bytes` grew | New or bigger events. Indexers and the refundable fee both pay for them. |
| The baseline file changed in the same pull request | The author accepted a cost increase. Check the size of the change is explained in the description. |

## Auditing a whole contract

Run the contract's tests with `burnrate::record` on each public function and look at `burnrate report`:

* the "most expensive scenarios per dimension" list shows which entry points are closest to a limit;
* the host cost type list shows where CPU goes (`WasmInsnExec` for contract code, `VmInstantiation` and
  `ParseWasm*` for Wasm size, crypto cost types for signature or hash work).

Compare the largest values with the per-transaction limits on Stellar Lab. A call that uses a large
share of a limit in a small test may exceed it with realistic data sizes.

## What Burnrate does not tell you

* It does not price a real transaction: inclusion fee, transaction size and live fee rates are not
  included. Use RPC `simulateTransaction` for that.
* A passing gate is not a security review.
