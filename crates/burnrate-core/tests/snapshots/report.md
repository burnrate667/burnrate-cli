### Burnrate report

| scenario | cpu | mem | read_entries | write_entries | read_bytes | write_bytes | events_bytes | fee | rent |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mint | 100,000 | 20,000 | 3 | 2 | 0 | 200 | 0 | 5,000 | 40 |

**Most expensive scenarios per dimension**

- `cpu`: `mint` (100,000)
- `mem`: `mint` (20,000)
- `read_entries`: `mint` (3)
- `write_entries`: `mint` (2)
- `write_bytes`: `mint` (200)
- `fee`: `mint` (5,000)
- `rent`: `mint` (40)

**Largest host cost types by CPU instructions**

_from the test budget, which also meters test harness work, so totals can exceed cpu; compare shares_

- `mint`: MemCpy 1,500, MemAlloc 900
