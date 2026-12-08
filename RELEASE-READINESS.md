# Release Readiness Audit

**Audit date:** 2026-12-08  
**Audited branch:** `main`  
**Audited commit:** `f30cc85d9f679557ab8b1625549c5257b5256fb1`  
**Project version:** `1.1.0` (Cargo manifest)

## Current status

This repository is buildable and its required CI checks passed on the audited main commit. It is not yet a published release: GitHub reports no published releases, and no release tag or release artifact was verified during this audit.

## Verified controls

- The repository is public, uses `main` as its default branch, and is not archived.
- The active `Protect main` ruleset (ID `28995282`) requires pull requests and the `Format, lint and test` and `Lint Markdown` checks. It requires branches to be up to date, blocks deletion and force pushes, and has no bypass actors.
- Required approving review count is zero. The ruleset therefore does not enforce a human approval; maintainers must still review changes before merging.
- The latest audited merge commit passed Rust CI and Markdown validation:
  - [Rust CI run](https://github.com/ViviBeri/github-graph-lab/actions/runs/48016799366)
  - [Markdown validation run](https://github.com/ViviBeri/github-graph-lab/actions/runs/48016799426)
- Rust CI runs rustfmt verification, Clippy with warnings denied, and all-target/all-feature tests. Its `git diff --check` step only checks unstaged working-tree changes against the index; it does not detect whitespace errors already committed in the checked-out revision.
- The Rust CI workflow grants repository write permission only to its same-repository formatting job. Its quality job is read-only and disables persisted checkout credentials.
- The Markdown workflow is read-only.
- The genuine-activity workflow has write permissions because it creates a dedicated activity branch and pull request. It disables persisted checkout credentials and configures Git authentication for the final Git operation.
- Dependabot is configured for weekly Cargo and GitHub Actions updates, with a maximum of five open update pull requests per ecosystem.
- The repository includes an ISC license.

## Items not verified or not configured

- No published GitHub release was found. No release tag or distributable binary was verified.
- GitHub Pages is not enabled for this repository.
- No CodeQL workflow or code-scanning configuration was found in the audited repository tree.
- The connected GitHub integration could not read Dependabot alert, code-scanning alert, or secret-scanning alert endpoints. Their current alert counts are therefore **unknown**, not zero.
- The integration could not read the branch-protection endpoint. The active repository ruleset was independently readable and is the source for the branch controls listed above.
- Repository-level Actions default-token settings were not independently readable. Workflow files do declare explicit permissions.
- Third-party Actions are referenced by major-version tags (for example, `actions/checkout@v7` and `actions/setup-node@v7`), not immutable full commit SHAs. The Rust toolchain action uses the moving `stable` channel. This is a supply-chain hardening opportunity, not evidence of a known compromise.

## Before publishing a release

1. Review the Security tab in GitHub and confirm Dependabot, code-scanning, and secret-scanning alert status. Resolve or explicitly document every actionable finding.
2. Decide whether to pin third-party Actions to verified full commit SHAs and update Dependabot configuration accordingly.
3. Select and document a release version. Confirm that the Cargo package version, release notes, and tag agree.
4. Run the documented format, Clippy, test, and release build commands against the exact release commit.
5. Create a GitHub release only after the release commit and all required checks are verified. Attach binaries only if reproducible build and distribution requirements have been established.

## Release decision

**Status: Not yet released.** The audited commit is CI-green and protected by an active ruleset, but the unverified security-alert state and absence of release metadata must be addressed or explicitly accepted before describing this repository as a published, fully release-ready product.
