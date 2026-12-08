# 🌸 GitHub Graph Lab

## Explore · Preview · Validate

A controlled Node.js lab for exploring contribution-grid coordinates and recording genuine project activity.

[![Repository maintenance](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml)
[![Markdown validation](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml/badge.svg?branch=main)](https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml)
![Node.js 24 or later](https://img.shields.io/badge/Node.js-24%2B-339933?logo=node.js&logoColor=white)
[![ISC License](https://img.shields.io/badge/License-ISC-blue.svg)](./LICENSE)

---

## 🌸 About the project

GitHub Graph Lab is a command-line project for exploring how dates map to a 53-week contribution-grid coordinate system. It previews proposed operations, records experiment data in `data.json`, and can create local Git commits when explicitly enabled.

The default mode is **dry-run**. Nothing is committed or pushed unless you deliberately pass the execution flags.

> [!IMPORTANT]
> This is an educational experiment, not a way to claim work that was not performed. Use it only for transparent testing in a repository you control. Do not misrepresent activity, employment, or contributions.

## ✨ Features

| Feature | Description |
| --- | --- |
| 53-week grid mapping | Maps week and weekday coordinates to configured dates |
| Safe preview | Shows planned operations without modifying files or Git history |
| Simulation safety | Synthetic graph operations are preview-only |
| Narrow file scope | Updates and stages only `data.json` |
| Genuine activity log | Requires an explicit manual workflow submission |
| Repository checks | Verifies the target branch, `origin` remote, and tracked-file state |
| Automated maintenance | Runs syntax, formatting, dependency-audit, and repository-health checks |
| Dependency monitoring | Dependabot monitors npm packages and GitHub Actions |

## 🛠️ Requirements

- Node.js 24 or later
- npm
- Git

## 🚀 Getting started

```bash
git clone https://github.com/ViviBeri/github-graph-lab.git
cd github-graph-lab
npm ci
```

## 🔎 Preview first

Every command runs in dry-run mode unless `--execute` is supplied.

```bash
# Preview the default sample batch
node index.js

# Preview one grid square (week 10, weekday 3)
node index.js --mark=10,3

# Preview eight randomly selected dates
node index.js --count=8

# Preview the built-in 7 × 53 example pattern
node index.js --example-pattern
```

The preview prints planned dates and operations. It does not write to `data.json`, create commits, or push changes.

## 🚫 Synthetic execution disabled

The graph simulator is preview-only. Passing `--execute` is rejected; synthetic dates must never be converted into Git commits.

## 📝 Genuine Activity Logging

To record work actually completed:

1. Open the repository's **Actions** tab.
2. Select **Log Genuine Project Activity**.
3. Select **Run workflow** on the `main` branch.
4. Enter a factual description of completed work (20–500 characters).
5. Run the workflow.

The workflow installs locked dependencies, runs `npm test`, records the current UTC date and authenticated GitHub actor, then commits the append-only activity log using `GITHUB_TOKEN`. It does not accept user-supplied dates. A push requires repository Actions permissions and branch rules to permit it.

### Activity data separation

| File | Purpose |
| --- | --- |
| `data.json` | Synthetic graph experiment data |
| `activity-log.jsonl` | Manually reported genuine project activity |

Never mix synthetic fixtures with genuine activity records.

## 🗓️ Grid coordinates

- **X:** week index, from `0` to `52`.
- **Y:** weekday index, from Sunday `0` to Saturday `6`.
- **Grid size:** 53 columns × 7 rows.

The configured date range must begin on a Sunday, end on a Saturday, and span exactly 53 weeks. The current configuration is defined in `index.js`.

## 📁 Data format

The `data.json` file stores one record per date.

| Field | Meaning |
| --- | --- |
| `x` | Week coordinate |
| `y` | Weekday coordinate |
| `count` | Number of experiment updates recorded for that date |
| `updatedAt` | Timestamp of the latest data update |

## 🧪 Tests and automation

Run the test suite locally:

```bash
npm test
```

GitHub Actions provides automated validation:

- **Daily maintenance:** syntax, formatting, dependency audit, and repository-health reporting.
- **Markdown validation:** checks Markdown files for common formatting issues.
- **Dependabot:** monitors npm dependencies and GitHub Actions versions.

The scheduled maintenance workflow is read-only with respect to repository contents. It does not run the graph script, create commits, or push changes.

## 🗂️ Project structure

```text
.
├── .github/
│   ├── dependabot.yml
│   └── workflows/
├── scripts/\n│   └── activity-log.js\n├── tests/
├── data.json
├── index.js
├── LICENSE
├── package.json
├── package-lock.json
└── README.md
```

## 🤝 Contributing

Contributions that improve correctness, safety, documentation, accessibility, or test coverage are welcome.

1. Open an issue describing the proposed change.
2. Create a focused feature branch.
3. Make a small, testable change.
4. Run `npm test` and review the complete diff.
5. Open a pull request with rationale and validation results.

Please do not submit changes that fabricate activity or encourage misleading use of contribution graphs.

## 📜 License

This project is licensed under the **ISC License**. You may use, copy, modify, and distribute the software under the terms in the [LICENSE](./LICENSE) file.

---

### ✿ ── Thank you for visiting GitHub Graph Lab ── ✿

[ViviBeri](https://github.com/ViviBeri) · [Repository](https://github.com/ViviBeri/github-graph-lab)
