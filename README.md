# GitHub Graph Lab

A Rust command-line lab for exploring GitHub contribution-grid coordinates and recording genuine project activity. The implementation uses the Rust standard library only; Node.js and npm are no longer required.

[![Rust CI](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml)
[![Markdown validation](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml)
![Rust stable](https://img.shields.io/badge/Rust-stable-orange?logo=rust)
[![ISC License](https://img.shields.io/badge/License-ISC-blue.svg)](./LICENSE)

## Scope

GitHub Graph Lab maps dates to a 53-week contribution-grid coordinate system. It previews experiment operations and records genuine project activity only through an explicit workflow submission.

**Synthetic contribution commits are disabled.** The simulator never writes commits, changes dates, or pushes graph experiments. The existing data.json remains experiment data and is not evidence of work performed.

## Requirements

- Rust stable toolchain
- Cargo
- Git (for repository workflows)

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

Coordinates use week index 0..52 and weekday index 0..6 (Sunday through Saturday). The configured range is 2025-12-07 through 2026-12-12.

## Genuine activity logging

1. Open the repository Actions tab.
2. Select Log Genuine Project Activity.
3. Run it on the main branch.
4. Enter a factual description of work actually completed (20–500 characters).

The workflow tests the Rust application, records the current UTC date and authenticated GitHub actor, and appends one JSONL record. It commits through GITHUB_TOKEN; repository Actions permissions and branch rules must allow that push. User-supplied dates are not accepted.

## Data separation

- data.json: synthetic graph experiment data.
- activity-log.jsonl: append-only, manually reported genuine activity.

## Automation

Rust CI runs formatting, Clippy with warnings denied, tests and whitespace validation. It is read-only. Dependabot continues monitoring GitHub Actions.

## Contributing

Submit focused changes with tests. Never fabricate activity or represent synthetic fixtures as genuine contributions.

## License

ISC. See LICENSE.
