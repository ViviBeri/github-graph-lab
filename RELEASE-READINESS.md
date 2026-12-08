# Release Readiness Audit

**Audit date:** 2026-12-08  
**Audited branch:** `main`  
**Audited commit:** `e07bc3ce10533b0fdc9383ea42ee625cca9b9080`  
**Project version:** `1.1.0` (Cargo manifest)

## Current status

The Rust implementation is merged to `main`. The post-merge Rust CI and Markdown validation checks passed on the audited commit. This is not a published release: no release publication has been verified.

## Verified controls

- The repository is public, uses `main` as its default branch, and is not archived.
- The active `Protect main` ruleset (ID `28995282`) requires pull requests and the `Format, lint and test` and `Lint Markdown` checks. It requires branches to be up to date, blocks deletion and force pushes, and has no bypass actors.
- Required approving review count is zero. The ruleset therefore does not enforce a human approval; maintainers must still review changes before merging.
- Post-merge validation on `e07bc3ce10533b0fdc9383ea42ee625cca9b9080`:
  - [Rust CI run](https://github.com/ViviBeri/github-graph-lab/actions/runs/48087742885)
  - [Markdown validation run](https://github.com/ViviBeri/github-graph-lab/actions/runs/48087742944)
- Rust CI runs rustfmt verification, Clippy with warnings denied, and all-target/all-feature tests. Its `git diff --check` step only checks unstaged working-tree changes against the index; it does not detect whitespace errors already committed in the checked-out revision.
- The Rust CI workflow grants repository write permission only to its same-repository formatting job. Its quality job is read-only and disables persisted checkout credentials.
- The Markdown workflow is read-only.
- The genuine-activity workflow has write permissions because it creates a dedicated activity branch and pull request. It disables persisted checkout credentials and configures Git authentication for the final Git operation.
- Dependabot is configured for weekly Cargo and GitHub Actions updates, with a maximum of five open update pull requests per ecosystem.
- The repository includes an ISC license.
- PR [#25](https://github.com/ViviBeri/github-graph-lab/pull/25) pins `actions/checkout`, `actions/setup-node`, and `dtolnay/rust-toolchain` to verified full commit SHAs. The Rust installer calls explicitly pass `toolchain: stable`. The compiler channel remains intentionally on stable.

## Items not verified or not configured

- No published GitHub release has been verified. No release tag or distributable binary has been verified in this audit.
- GitHub Pages is not enabled for this repository.
- No CodeQL workflow or code-scanning configuration was found in the audited repository tree.
- The connected GitHub integration could not read Dependabot alert, code-scanning alert, or secret-scanning alert endpoints. Their current alert counts are therefore **unknown**, not zero.
- The integration could not read the branch-protection endpoint. The active repository ruleset was independently readable and is the source for the branch controls listed above.
- Repository-level Actions default-token settings were not independently readable. Workflow files do declare explicit permissions.

## Before publishing a release

1. Review the Security tab in GitHub and confirm Dependabot, code-scanning, and secret-scanning alert status. Resolve or explicitly document every actionable finding.
2. Select and document the release version. Confirm that the Cargo package version, release notes, and tag agree.
3. Run the documented format, Clippy, test, and release build commands against the exact release commit.
4. Create a GitHub release only after the release commit and all required checks are verified. Attach binaries only if reproducible build and distribution requirements have been established.

## Release decision

**Status: Not yet released.** The audited commit is CI-green and protected by an active ruleset, and third-party workflow actions are now pinned to immutable SHAs. The security-alert state remains unverified, and no release metadata or artifact has been verified. Do not describe the repository as a published release until those items are addressed or explicitly accepted.
