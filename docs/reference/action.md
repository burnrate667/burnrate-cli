# GitHub Action

The action lives in its own repository,
[`burnrate667/ballast-action`](https://github.com/burnrate667/ballast-action). The name is a mistake
carried over from another project; the repository is due to be renamed `burnrate-action`. Until then,
use the current name.

It is a composite action. One bash script (`scripts/run.sh`) does the work:

1. installs the CLI with `cargo install` (or uses one already on `PATH`);
2. deletes stale `*.json` files in the measurements directory and runs your test command with
   `BURNRATE_DIR` set to an absolute path and `GH_TOKEN` / `GITHUB_TOKEN` removed from its environment;
3. without a baseline: writes `burnrate report` and passes; with one: runs
   `burnrate compare --format md`, prints the report and appends it to the job summary;
4. on pull requests, creates or updates one comment that starts with `<!-- burnrate-report -->`;
5. with `update-baseline: true` on a push to the default branch, refreshes the baseline and opens a pull
   request from the branch `burnrate/update-baseline`;
6. exits with the `compare` exit code (1 on regression).

## Inputs

| Input | Default | Description |
|---|---|---|
| `test-command` | `cargo test` | Command that records measurements. Runs in `bash` |
| `working-directory` | `.` | Directory for all commands |
| `baseline` | `.burnrate/baseline.json` | Committed baseline file |
| `measurements` | `target/burnrate` | Where tests write measurements; passed to tests as `BURNRATE_DIR` |
| `thresholds` | `cpu:+5%,fee:+10%` | See [Thresholds](thresholds.md) |
| `fail-on-missing` | `false` | Fail when a baseline scenario was not measured |
| `comment` | `true` | Create or update the pull request comment |
| `update-baseline` | `false` | On pushes to the default branch, open a baseline pull request |
| `burnrate-install` | `cargo` | `cargo` builds the CLI; `path` uses `burnrate` on `PATH` |
| `burnrate-source` | CLI repository URL | Git URL for `cargo install --git` |
| `burnrate-ref` | `main` | Commit, branch or tag to install. Pin a commit SHA |
| `github-token` | `github.token` | Token for comments and baseline pull requests |

## Outputs

| Output | Description |
|---|---|
| `regressed` | `true` when a threshold was exceeded |
| `report-path` | Path of the Markdown report |

## Permissions

| Feature | Permissions |
|---|---|
| Gate only | `contents: read` |
| Pull request comment | `pull-requests: write` |
| Baseline pull request | `contents: write`, `pull-requests: write`, and the repository setting that lets Actions create pull requests |

Pull requests from forks receive a read-only token; the comment is then skipped with a warning and the
gate still runs.

## Security notes

* `test-command` is shell code. Set it only in your workflow file, never from pull request titles, branch
  names or other untrusted text.
* Your tests run code from the pull request. `actions/checkout` stores the job token in `.git/config`
  unless you set `persist-credentials: false`, so tests could read it. Use `persist-credentials: false`
  and `contents: read` on pull request jobs, and run `update-baseline` in a separate job on `push`.
* Never use `pull_request_target` to run this action on code from forks.
