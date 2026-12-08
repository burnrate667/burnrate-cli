# Thresholds

A threshold list is comma separated `metric:limit` pairs, for example:

```text
cpu:+5%,fee:+10%,write_bytes:+0,*:+20%
```

## Limits

| Limit | Meaning |
|---|---|
| `+5%` | May grow by at most 5 percent of the baseline value |
| `+100` | May grow by at most 100 units (instructions, bytes, entries or stroops) |
| `+0` | May not grow at all |

The leading `+` is optional. Negative limits are rejected. Decreases never fail.

## Metrics

| Name | Unit | Test mode |
|---|---|---|
| `cpu` | CPU instructions | yes |
| `mem` | bytes | yes |
| `read_entries` | ledger entries | yes |
| `write_entries` | ledger entries | yes |
| `read_bytes` | bytes (disk reads) | yes |
| `write_bytes` | bytes | yes |
| `events_bytes` | bytes | yes |
| `tx_size` | bytes | no (always empty) |
| `fee` | stroops, resource fee without rent | yes |
| `rent` | stroops | yes |

`*` sets the limit for every metric that has no entry of its own. Metrics without a limit are shown but
never fail. If the same metric appears twice, the last entry wins.

## Exact rules

For baseline value `b` and current value `c`, with `delta = c - b`:

* `delta <= 0` never fails;
* an absolute limit `+N` fails when `delta > N`;
* a percent limit `+P%` fails when `delta * 100 > b * P`;
* a percent limit on a baseline of `0` fails on any growth (the relative increase is infinite).

## Worked examples

| Metric | Baseline | Current | Limit | Result |
|---|---:|---:|---|---|
| `cpu` | 1,000,000 | 1,049,999 | `+5%` | pass (+4.9999%) |
| `cpu` | 1,000,000 | 1,050,001 | `+5%` | **fail** (+5.0001%) |
| `write_bytes` | 300 | 300 | `+0` | pass |
| `write_bytes` | 300 | 301 | `+0` | **fail** |
| `events_bytes` | 0 | 8 | `+50%` | **fail** (growth from zero) |
| `fee` | 80,000 | 60,000 | `+10%` | pass (decrease) |

## Default

`cpu:+5%,fee:+10%`. Pass an empty string (`--threshold ""`) to report without failing on any metric.

## Choosing limits

* Start with the default and `write_bytes:+0`: storage layout changes are rarely accidental.
* CPU numbers in test mode are deterministic, so `cpu:+0` is possible for code that should never change
  cost. Small percentage limits tolerate harmless refactors.
* Per-scenario overrides (for example `token_transfer/cpu:+2%`) are a planned
  [Wave issue](../wave-issues.md).
