# GitHub Graph Lab

A dependency-free Rust command-line lab for exploring GitHub contribution-grid coordinates and recording genuine project activity.

[![Rust CI](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml)
[![Markdown validation](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml)
![Rust stable](https://img.shields.io/badge/Rust-stable-orange?logo=rust)
[![ISC License](https://img.shields.io/badge/License-ISC-blue.svg)](./LICENSE)

**Last automated maintenance:** <!-- DAILY_MAINTENANCE_TIMESTAMP -->2026-12-19 13:46:38 IST<!-- /DAILY_MAINTENANCE_TIMESTAMP -->

## Scope

GitHub Graph Lab maps dates to a 53-week contribution-grid coordinate system. It previews experiment operations and prepares a pull request for manually reported genuine project activity.

**Synthetic contribution commits are disabled.** The simulator never writes commits, changes dates, or pushes graph experiments. The existing `data.json` remains experiment data and is not evidence of work performed.

## Requirements

- Rust stable toolchain
- Cargo

## Build and test

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo build --release
```

## Preview commands

```bash
cargo run
cargo run -- --mark=10,3
cargo run -- --count=8
cargo run -- --example-pattern
```

Coordinates use week index 0..52 and weekday index 0..6 (Sunday through Saturday). The configured range is 2025-12-07 through 2026-12-12. Batch previews select evenly spaced dates and display each planned square. Every command is preview-only.

## Genuine activity logging

1. Open the repository Actions tab.
2. Select **Prepare Genuine Activity Log PR**.
3. Run it on the `main` branch.
4. Enter a factual description of work actually completed (20–500 characters).
5. Review the generated pull request and merge it only if the record is accurate.

The workflow runs Rust tests, records the current UTC date and authenticated GitHub actor, and prepares an append-only JSONL record on a dedicated branch. It opens a pull request instead of pushing directly to `main`. A stable workflow run ID prevents duplicate records when a run is retried. User-supplied dates are not accepted.

## Data separation

- `data.json`: synthetic graph experiment data.
- `activity-log.jsonl`: append-only, manually reported genuine activity.

## CI, security and repository protection

The default branch is protected by the active **Protect main** repository ruleset.

- Changes to the default branch must arrive through a pull request.
- The required checks are **Format, lint and test** and **Lint Markdown**.
- Pull request branches must be up to date before merging.
- Force pushes and deletion of the default branch are blocked.
- No bypass actors are configured. Required human approvals are set to zero so a solo maintainer is not blocked from merging after the required checks pass.

Rust CI verifies formatting, Clippy and tests. Its `git diff --check` step checks unstaged working-tree changes against the index; it does not validate whitespace errors already committed in the checked-out revision. At workflow level it has read-only contents permission. Every same-repository pull-request formatting job receives `contents: write` permission; the commit and push occur only when rustfmt produces staged changes, and are limited to that pull-request branch. The quality job uses read-only permissions and disables persisted checkout credentials. Fork pull requests and scheduled runs do not receive the formatting write job.

Markdown validation is read-only. The genuine-activity workflow receives contents and pull-request write permissions because it must create the activity branch and open a pull request; checkout credentials are not persisted and Git authentication is configured for the final Git operation.

Dependabot checks both Cargo dependencies and GitHub Actions weekly. Dependency update pull requests should be reviewed, especially major-version updates, before merging.

See [RELEASE-READINESS.md](./RELEASE-READINESS.md) for the latest verified repository controls, CI status, release limitations, and pre-release checklist.

## Contributing

Submit focused changes with tests. Never fabricate activity or represent synthetic fixtures as genuine contributions. All changes to the default branch must follow the repository ruleset and pass its required status checks.

## License

ISC. See [LICENSE](./LICENSE).
