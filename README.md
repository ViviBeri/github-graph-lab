# GitHub Graph Lab

A small learning project for exploring GitHub profile achievements and understanding how contribution-grid dates map to a 7 × 53 calendar. It combines a searchable achievement reference website with a guarded Node.js contribution-grid experiment.

> **Integrity note:** The illustrations in this repository are original practice graphics, not official GitHub achievement artwork. The graph script is intended for controlled experiments in a test repository. Do not use generated commits to misrepresent work, manufacture public activity, or claim achievements that GitHub has not awarded.

## Project features

### Interactive achievement catalogue

The responsive catalogue lives in [site/](site/) and provides:

- Search across achievement names, descriptions, statuses, and keywords.
- Filters for achievement references, experimental entries, historical entries, and profile highlights.
- Accessible status labels and an empty state when no entries match.
- Original practice illustrations from [assets/badges/](assets/badges/).

See [ACHIEVEMENTS.md](ACHIEVEMENTS.md) for eligibility notes, historical entries, profile highlights, and reference progression. GitHub controls achievement eligibility and award decisions; verify current details on your own profile and in the [official profile documentation](https://docs.github.com/en/account-and-profile/reference/profile-reference).

### Contribution-grid experiment

The root [index.js](index.js) script maps dates to a 7 × 53 contribution-grid coordinate system and supports three experiment modes:

- Mark one square by week and weekday.
- Select a requested number of dates.
- Draw a sample diagonal pattern.

The script defaults to **dry-run mode**. It prints the planned work without creating commits, changing `data.json`, or pushing to a remote.

## Getting started

Requirements: Node.js 24 (the CI workflow uses Node.js 24) and npm.

```bash
npm ci
```

### Preview the website

Open [site/index.html](site/index.html) in a browser. The catalogue is static HTML, CSS, and JavaScript; it does not require a build step or a development server.

### Run the graph experiment safely

All commands below are dry runs unless `--execute` is supplied.

```bash
# Preview five randomly selected dates (the default)
node index.js

# Preview one square: week 10, weekday 3
node index.js --mark=10,3

# Preview 12 randomly selected dates
node index.js --count=12

# Preview the example diagonal pattern
node index.js --example-pattern
```

#### Coordinate system

- `x` is the week column, from `0` to `52`.
- `y` is the weekday row: Sunday `0` through Saturday `6`.
- The configured date range is 23 November 2025 through 28 November 2026.
- The range must start on Sunday, end on Saturday, and cover exactly 53 weeks.
- Set `CONFIG.skipWeekends` to `true` in [index.js](index.js) to skip Saturday and Sunday.

#### Execution safeguards

Execution is deliberately opt-in:

- `--execute` creates local commits and updates only `data.json`.
- `--push` additionally pushes the batch to `origin`; it requires `--execute`.
- The script requires the current branch to be `main`, an `origin` remote, and no staged or modified tracked files.
- Only `data.json` is staged by the script; it does not use `git add .`.

Example syntax (do not run against a repository whose public contribution history you intend to represent as genuine work):

```bash
# Create the selected local commit(s), without pushing
node index.js --mark=10,3 --execute

# Create the selected commit(s) and push to origin/main
node index.js --mark=10,3 --execute --push
```

Use this feature only in a disposable or dedicated test repository that you control. Review the configuration and Git status before enabling execution. A dry run is the recommended default.

## Tests and validation

Run the automated tests with:

```bash
npm test
```

The test suite uses Node.js's built-in test runner and checks contribution-grid date/coordinate safeguards, execution safety invariants, and the catalogue's search, filtering, and rendering contract.

The repository workflows provide additional checks:

- `.github/workflows/markdown.yml` — Markdown lint validation.
- `.github/workflows/daily-maintenance.yml` — JavaScript syntax checks and automated tests on pull requests, plus a scheduled validation run.
- `.github/workflows/pages.yml` — GitHub Pages deployment when website or badge assets change on `main`.

To publish the website, set the repository's Pages build and deployment source to **GitHub Actions** under **Settings → Pages**. The deployment workflow publishes the contents of `site/` and `assets/badges/`.

## Achievement gallery

The gallery uses original practice illustrations created for this repository. They are **not official GitHub achievement artwork** and do not indicate that an achievement has been earned.

| Illustration | Achievement | Practice focus |
| --- | --- | --- |
| ![Starstruck practice illustration](assets/badges/starstruck.svg) | **Starstruck** | Build a useful project that earns genuine community interest. |
| ![Quickdraw practice illustration](assets/badges/quickdraw.svg) | **Quickdraw** | Respond constructively to a real issue or pull request. |
| ![Pair Extraordinaire practice illustration](assets/badges/pair-extraordinaire.svg) | **Pair Extraordinaire** | Collaborate on substantive work with accurate co-author attribution. |
| ![Pull Shark practice illustration](assets/badges/pull-shark.svg) | **Pull Shark** | Submit focused pull requests that are accepted and merged. |
| ![Galaxy Brain practice illustration](assets/badges/galaxy-brain.svg) | **Galaxy Brain** | Provide useful answers in GitHub Discussions. |
| ![YOLO practice illustration](assets/badges/yolo.svg) | **YOLO** | Understand direct merge workflows and their review trade-offs. |
| ![Public Sponsor practice illustration](assets/badges/public-sponsor.svg) | **Public Sponsor** | Support maintainers through GitHub Sponsors if you choose. |
| ![Heart on Your Sleeve practice illustration](assets/badges/heart-on-your-sleeve.svg) | **Heart on Your Sleeve** | Older community-listed entry; reported experimental/disabled in the cited community reference (2026-07-25). |
| ![Open Sourcerer practice illustration](assets/badges/open-sourcerer.svg) | **Open Sourcerer** | Older community-listed entry; reported experimental/disabled in the cited community reference (2026-07-25). |

## Progress tracking

Use [PROGRESS.md](PROGRESS.md) to record genuine contribution evidence and verify awards on your GitHub profile. Practice completed is not the same as an achievement awarded. Keep personal tracking notes in your own fork or private copy.

## Repository structure

- `index.js` — guarded contribution-grid experiment CLI.
- `data.json` — date-to-grid data written by the experiment when execution is explicitly enabled.
- `site/` — responsive, searchable GitHub Pages catalogue.
- `assets/badges/` — original decorative practice illustrations.
- `test/` — automated Node.js tests.
- `ACHIEVEMENTS.md` — achievement catalogue and eligibility reference.
- `PROGRESS.md` — practice and evidence tracker.
- `ASSETS.md` — illustration and asset notes.
- `CONTRIBUTING.md` — contribution standards.
- `.github/workflows/` — Markdown validation, repository checks, and Pages deployment.

## Ground rules

- Useful work comes before badge counts.
- Never manufacture issues, reviews, commits, stars, or reactions to misrepresent contribution.
- Never add false co-author attribution.
- Distinguish achievement badges from profile highlights and historical badges.
- GitHub controls eligibility and can change requirements.
- Do not redistribute third-party badge artwork without checking applicable rights.
- Keep experiments isolated from repositories whose public contribution history is intended to represent genuine work.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. Keep changes focused, review the rendered Markdown, and run `npm test` for code or catalogue changes.

## Official documentation

- [GitHub profile achievements and profile reference](https://docs.github.com/en/account-and-profile/reference/profile-reference)
- [GitHub Pages documentation](https://docs.github.com/en/pages)
