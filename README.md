# GitHub Graph Lab

A controlled Node.js experiment for generating date-based Git commits and studying how they appear in GitHub contribution graphs.

## Scope

- Map dates to a 53-week contribution-grid coordinate system.
- Preview planned contribution updates without changing the repository.
- Create local, date-stamped commits that update only `data.json`.
- Push a completed batch only when explicitly requested with `--push`.
- Validate repository state before any commit operation.

This project is an experimentation tool, not a contribution generator for misrepresenting work. Use it only with transparent, legitimate test data in a repository you control.

## Requirements

- Node.js 24 or later
- npm
- Git

## Install

```bash
npm ci
```

## Run safely

The default command is a dry run. It prints the planned operations and makes no changes.

```bash
node index.js
node index.js --mark=10,3
node index.js --count=8
node index.js --example-pattern
```

## Execute locally

Execution requires the explicit `--execute` flag. It creates local commits and updates only `data.json`.

```bash
node index.js --execute --mark=10,3
node index.js --execute --count=8
node index.js --execute --example-pattern
```

To push the resulting batch to `origin/main`, add `--push` as well:

```bash
node index.js --execute --push --count=8
```

The script refuses to run commit operations unless the current branch is `main`, an `origin` remote exists, and there are no staged or modified tracked files. Review the selected dates and your repository state before using execution or push flags.

## Data format

`data.json` stores one entry per date, including the grid coordinates, update count, and last update timestamp.

## Automation

- `.github/workflows/daily-maintenance.yml` runs syntax, whitespace, dependency-audit, and repository-health checks.
- `.github/dependabot.yml` monitors npm and GitHub Actions dependencies.
- `.github/workflows/markdown.yml` validates Markdown changes.

All automation is read-only with respect to repository contents. The scheduled workflow does not run the graph script, create commits, or push changes.

## License

See the repository's license metadata and files before reusing this project.
