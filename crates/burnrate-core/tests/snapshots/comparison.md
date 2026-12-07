### Burnrate fee report

**1 scenario(s) exceeded their thresholds.**

- `transfer`
  - cpu: 200,000 -> 260,000 (+60,000, +30.0%; limit +5%)
  - write_bytes: 300 -> 420 (+120, +40.0%; limit +0)
  - fee: 8,000 -> 9,500 (+1,500, +18.8%; limit +10%)

<details><summary>Per-scenario table</summary>

| scenario | status | cpu | mem | read_entries | write_entries | read_bytes | write_bytes | events_bytes | fee | rent |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mint | ok | 100,500 (+0.5%) | 20,000 (+0.0%) | 3 (+0.0%) | 2 (+0.0%) | 0 (0.0%) | 200 (+0.0%) | 0 (0.0%) | 5,000 (+0.0%) | 40 (+0.0%) |
| transfer | REGRESSED | 260,000 (+30.0%) ! | 20,000 (+0.0%) | 3 (+0.0%) | 2 (+0.0%) | 0 (0.0%) | 420 (+40.0%) ! | 0 (0.0%) | 9,500 (+18.8%) ! | 40 (+0.0%) |

`!` marks a metric over its threshold.

</details>
