# Guide: CI maintainers

You own the repository's workflows and want pull requests that make contract calls more expensive to
fail. There are two options.

## Option A: the GitHub Action

The [Burnrate Action](../reference/action.md) runs your tests, compares with the committed baseline,
writes the report to the job summary and keeps one pull request comment up to date.

```yaml
name: Fee gate
on:
  pull_request:
permissions:
  contents: read
  pull-requests: write
jobs:
  burnrate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: burnrate667/ballast-action@<commit-sha>
        with:
          test-command: cargo test --locked
          thresholds: "cpu:+5%,fee:+10%,write_bytes:+0"
```

The action repository is currently named `ballast-action` and is due to be renamed
`burnrate-action`. Pin a commit SHA until a release tag exists.

## Option B: plain CLI steps

```yaml
      - run: cargo install --locked --git https://github.com/burnrate667/burnrate-cli --rev <sha> burnrate-cli
      - run: cargo test --locked
      - run: burnrate compare --format md --threshold "cpu:+5%,fee:+10%" >> "$GITHUB_STEP_SUMMARY"
```

`burnrate compare` exits 1 on a regression, which fails the step.

## Measuring Wasm in CI

Build the Wasm before the tests and register it in the tests (see the
[contract developer guide](contract-developers.md)). With the official Stellar CLI action:

```yaml
      - uses: stellar/stellar-cli@v30.0.1
      - run: stellar contract build
```

The baseline must be produced the same way (Wasm or native) as the measurements in CI.

## Keeping the baseline current

* **Manual:** contributors run `burnrate baseline` and commit the file when a cost increase is intended.
  Reviewers see the change in the diff.
* **Automatic:** a separate job on pushes to `main` with `update-baseline: true` opens a pull request
  `burnrate/update-baseline`. It needs `contents: write`, `pull-requests: write` and the repository
  setting "Allow GitHub Actions to create and approve pull requests".

Keep the write-permission job separate from the pull request job: the tests in a pull request are
code written by the pull request author.

## Required status checks

Once the gate is stable, make the job a required status check in branch protection so a regression
cannot be merged without a baseline change that a reviewer approved.

## Cost of running the gate

The action compiles the CLI with `cargo install` on every run unless you cache `~/.cargo` or install it
in an earlier step and use `burnrate-install: path`. Prebuilt release binaries are a planned
[Wave issue](../wave-issues.md).
