# 🌸 GitHub Graph Lab

<p align="center">
  <strong>Explore · Preview · Validate</strong><br />
  A controlled Node.js lab for exploring date-based Git commits and GitHub contribution-grid coordinates.
</p>

<p align="center">
  <a href="https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml"><img src="https://github.com/ViviBeri/github-graph-lab/actions/workflows/daily-maintenance.yml/badge.svg?branch=main" alt="Repository maintenance" /></a>
  <a href="https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml"><img src="https://github.com/ViviBeri/github-graph-lab/actions/workflows/markdown.yml/badge.svg?branch=main" alt="Markdown validation" /></a>
  <img src="https://img.shields.io/badge/Node.js-24%2B-339933?logo=node.js&logoColor=white" alt="Node.js 24 or later" />
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-ISC-blue.svg" alt="ISC license" /></a>
</p>

<p align="center">
  <img src="assets/anime-lab-mascot.svg" alt="Original anime-inspired GitHub Graph Lab mascot with a contribution grid and terminal" width="100%" />
</p>

<p align="center">
  <sub>✦ ── さくら • Sakura Lab • Git Experiments ── ✦</sub><br />
  <sub>Original anime-inspired mascot artwork · No third-party character or franchise artwork</sub>
</p>

---

## 🌸 About the project

The README includes original anime-inspired artwork created for this repository. The illustration is stored locally at [`assets/anime-lab-mascot.svg`](assets/anime-lab-mascot.svg), so it does not depend on an external image host.

GitHub Graph Lab is a command-line project for exploring how dates map to a 53-week contribution-grid coordinate system. It previews proposed operations, records experiment data in `data.json`, and can create local Git commits when explicitly enabled.

The default mode is **dry-run**. Nothing is committed or pushed unless you deliberately pass the execution flags.

> [!IMPORTANT]
> This is an educational experiment, not a way to claim work that was not performed. Use it only for transparent testing in a repository you control. Do not misrepresent activity, employment, or contributions.

## ✨ Features

| Feature | Description |
| --- | --- |
| 53-week grid mapping | Maps week and weekday coordinates to configured dates |
| Safe preview | Shows planned operations without modifying files or Git history |
| Explicit execution | Requires `--execute` before local commits are created |
| Narrow file scope | Updates and stages only `data.json` |
| Guarded push | Requires both `--execute` and `--push` |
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

## ⚙️ Execute locally

Execution is opt-in. Review the configured date range and working tree first.

```bash
# Create local commits for one selected grid square
node index.js --execute --mark=10,3

# Create eight local commits
node index.js --execute --count=8

# Execute the built-in example pattern
node index.js --execute --example-pattern
```

These commands create local commits only. They do not push automatically.

### Push explicitly

To push a completed batch to `origin/main`, provide both flags:

```bash
node index.js --execute --push --count=8
```

Execution is guarded by checks that require:

- The current branch to be `main`.
- An `origin` remote to be configured.
- No staged changes or modifications to tracked files.

Only `data.json` is staged; the script does not use `git add .`.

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
├── tests/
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

<p align="center">
  <sub>✿ ── Thank you for visiting GitHub Graph Lab ── ✿</sub><br />
  <a href="https://github.com/ViviBeri">ViviBeri</a> · <a href="https://github.com/ViviBeri/github-graph-lab">Repository</a>
</p>
