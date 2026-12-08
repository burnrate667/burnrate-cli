# Security

## Reporting a vulnerability

Use GitHub's private vulnerability reporting: the "Report a vulnerability" button on the Security tab of
[burnrate-cli](https://github.com/burnrate667/burnrate-cli/security) or of the action repository. Do not
open a public issue. Include the version or commit, steps to reproduce and the impact.

## Scope

In scope:

* the `burnrate`, `burnrate-core` and `burnrate-cli` crates;
* the GitHub Action's script and `action.yml`;
* handling of measurement and baseline files, which are untrusted input.

Out of scope:

* the example token contract, which is for demonstration only and must not hold real value;
* vulnerabilities in `soroban-sdk`, the Stellar CLI or GitHub Actions themselves (report them upstream).

## Not audited

Burnrate has not been audited. Its numbers are estimates from the `soroban-sdk` test environment. A
passing gate is neither a security review nor a fee guarantee.

## Design choices that matter

* No keys or secrets are needed, and test mode never opens a network connection.
* Scenario names are restricted to `A-Z a-z 0-9 - _ .` when recorded and when read, and cleaned before
  they are written into Markdown.
* The action removes `GH_TOKEN` and `GITHUB_TOKEN` from the environment of your test command. Use
  `persist-credentials: false` with `actions/checkout` on pull request jobs so the token is not left in
  `.git/config` either.
* `scripts/testnet-check.sh` creates a throwaway testnet key in a temporary directory and deletes it on
  exit. It only targets testnet.
