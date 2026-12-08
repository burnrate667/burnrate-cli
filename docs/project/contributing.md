# Contributing

Burnrate takes part in the [Stellar Wave](https://www.drips.network/wave/stellar) program on Drips.
Issues labelled `Stellar Wave` are sized so one contributor can finish them within a Wave.

## How to pick up an issue

1. Read the issue's Summary, Acceptance Criteria and Tech Stack. The full list is in
   [Wave issues](../wave-issues.md).
2. Comment on the issue to ask for it, and wait to be assigned before you start.
3. Fork the repository and create a branch.
4. Make the change with tests. Keep `burnrate-core` free of Soroban and network dependencies.
5. Run the checks:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo test --workspace --locked
   bash examples/walkthrough.sh
   ```

6. Update `CHANGELOG.md` and any page in `docs/` your change affects.
7. Open a pull request with a [Conventional Commits](https://www.conventionalcommits.org/) title and
   `Closes #<issue>` in the description.

## Review

A maintainer reviews every pull request. CI must be green. Changes to Markdown output need updated
snapshots (`UPDATE_SNAPSHOTS=1 cargo test -p burnrate-core`) and a reviewed snapshot diff.

## Maintainer

| Name | GitHub |
|---|---|
| Adeniyi Eniola | [@Ennyblack](https://github.com/Ennyblack) |
