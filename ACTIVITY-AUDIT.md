# Contribution Activity Audit

**Audit date:** 2026-12-08  
**Repository:** `ViviBeri/github-graph-lab`  
**Default branch:** `main`  
**Requested review window:** 2026-07-08 through 2026-12-08

## Findings

- GitHub reports that this repository was created on **2026-11-24**. It did not exist during 2026-07-08 through 2026-11-23, so this repository cannot provide genuine project activity for that earlier period.
- The visible commit history contains date-labelled graph-experiment commits outside the repository's creation date, including entries dated 2025-11-29, 2026-02-06, 2026-03-05, and 2026-04-03. These are test/backdated experiment records, not evidence that this repository was active on those dates.
- `data.json` is an experiment dataset. Its date keys and grid coordinates must not be treated as proof of work performed on those dates.
- The repository's own CLI deliberately supports date-based commit experiments. Using that capability to fill every blank day would create a misleading contribution history.

## Decision

No commits have been manufactured for empty dates. No historical dates have been rewritten. This audit is recorded as a present-day repository change.

## Safe way to build a genuine contribution history

1. Commit real code, tests, documentation, or issue work when it is performed.
2. Keep experiment fixtures clearly labelled as synthetic data.
3. Use dry-run mode when testing date/grid calculations.
4. Do not use backdated commits to imply work that did not happen.
5. Review the repository's actual GitHub contribution graph separately from the lab's `data.json` visualization.

## Scope limitation

This audit uses the repository creation metadata, visible commit history, and current `data.json`. It does not establish what work may have been performed in other repositories or outside GitHub.
