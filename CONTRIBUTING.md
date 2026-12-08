# Contributing

1. Pick an issue (see [docs/wave-issues.md](docs/wave-issues.md)) and say you are working on it.
2. Run before opening a pull request:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   bash examples/walkthrough.sh
   ```

3. Markdown output is snapshot tested. After an intended change, run
   `UPDATE_SNAPSHOTS=1 cargo test -p burnrate-core` and review the diff.
4. Keep `burnrate-core` free of Soroban and network dependencies. Test mode must stay offline.
5. Use [Conventional Commits](https://www.conventionalcommits.org/), update `CHANGELOG.md`, and write
   `Closes #<issue>` in the pull request.
