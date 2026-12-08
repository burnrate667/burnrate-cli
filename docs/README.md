# Burnrate

Burnrate is a fee profiler for Soroban smart contracts on Stellar. It records what each contract call
costs inside the tests you already have, stores those costs as a baseline file in your repository, and
fails continuous integration when a change makes a call more expensive than you allow.

## The problem

Every Soroban call pays a **resource fee** for CPU instructions, ledger entry reads and writes, bytes
read and written, events and transaction size, plus **rent** to keep storage alive. Each of these also
has a per-transaction limit set by validator vote
([Stellar docs](https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering)).

A code change can raise those costs while every functional test still passes. In the
[worked example](concepts/worked-example.md), one extra loop of storage writes in a token `transfer`
doubles its CPU instructions (61,704 to 124,057) and raises its estimated resource fee by 133%
(12,541 to 29,233 stroops), which is about 1,669 XLM more per million transfers. No test fails.

## The mechanism

1. In a test, call `burnrate::record(&env, "token_transfer")` right after the call you care about. It
   reads `env.cost_estimate()` from `soroban-sdk` and writes `target/burnrate/token_transfer.json`.
2. `burnrate baseline` stores all measurements in `.burnrate/baseline.json`, which you commit.
3. On every pull request, `burnrate compare` diffs new measurements against the baseline and exits 1 when
   a threshold such as `cpu:+5%,fee:+10%` is exceeded.
4. The GitHub Action posts the diff as one pull request comment and can open a pull request that
   refreshes the baseline when a cost increase is accepted.

No network access, keys or accounts are needed. Everything runs in `cargo test`.

## Technical foundation

* `soroban-sdk` 30 test utilities: `cost_estimate().resources()`, `fee()` and `budget()`.
* The host's deterministic metering, so the same code gives the same numbers on every machine.
* Plain JSON files, so baselines are reviewed in the same diff as the code.

## Where to start

| You are | Read |
|---|---|
| New to Soroban fees | [How Soroban fees work](concepts/fees.md) |
| A contract developer | [Contract developers](guides/contract-developers.md) |
| Setting up CI | [CI maintainers](guides/ci-maintainers.md) |
| Reviewing a pull request or auditing | [Reviewers and auditors](guides/reviewers.md) |
| Contributing to Burnrate | [Setup and architecture](developer/setup.md) and [Wave issues](wave-issues.md) |

## Status

Version 0.1.0, unreleased. Test mode works and is tested in CI; simulation of deployed contracts is
planned. See [Limitations and roadmap](project/limitations.md).

## Repositories

| Repository | Role |
|---|---|
| [burnrate667/burnrate-cli](https://github.com/burnrate667/burnrate-cli) | Helper crate, core library, CLI, example contract, these docs |
| [burnrate667/ballast-action](https://github.com/burnrate667/ballast-action) | GitHub Action wrapping the CLI (to be renamed `burnrate-action`) |

## Maintainer

| Name | GitHub |
|---|---|
| Adeniyi Eniola | [@Ennyblack](https://github.com/Ennyblack) |

Burnrate is licensed under Apache-2.0.
