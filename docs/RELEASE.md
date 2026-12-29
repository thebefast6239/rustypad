# Release process

This document describes the technical release flow for rustypad. The owner's
Russian step-by-step guides (`OWNER_GUIDE.md`, `docs/MANUAL_TESTING.md`; the
historical first-release guide `docs/FIRST_RELEASE.md` covers 0.1.0 only) are
kept locally, ignored by Git, and are not part of the public repository.

## Readiness stages (never merge them)

**Current repository state (2026-12-29): version 0.1.2 is a local release
candidate only.** `Cargo.toml`/`Cargo.lock` root/`assets/windows/rustypad.rc`
are 0.1.2 (`4795261`; final code HEAD `73584a0`); all commits are local and
not pushed; no tag, public CI run, GitHub Release, official ZIP, VirusTotal
link or catalog PR exists for 0.1.2. The latest public release and catalog
listing remain **0.1.1**. Local 0.1.2 Stage A evidence (candidate): `check.bat`
exit 0; `cargo test --locked` reports **480 passed** = 355 lib + 17
`encodings` + 41 `file_io` + 10 `language` + 10 `recent` + 16 `recovery` + 7
`session` + 8 `settings` + 11 `startup` + 5 `theme_contrast`, with **11
file-symlink test bodies skipped locally** (`SKIP ... Windows error 1314`; **469
executed locally**; public CI not yet run for 0.1.2, so they are not verified
for 0.1.2 in any environment yet); **final QA on the 0.1.2 build (HEAD
`73584a0`; release exe 17,378,304 B, VERSIONINFO 0.1.2, SHA-256
`031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL PASS,
no defects** — final E2E `test-tabs-e2e.ps1` 11/11,
`test-recovery-e2e.ps1` 11/11, new `test-ui-e2e.ps1` 25/25 (`E2E_UI_OK`, no
flakes/retries; earlier 25/25 on `bd37eb3` in PS 5.1 ×2, `.bat`, PS 7.7.1);
de-DE discard recheck 9/9 (fr-FR `Supprimer` spot-check PASS, 125% fits, no
missing glyphs); startup/Open error real GUI checks 28/28 (single missing path
Enter/Escape/OK/WM_CLOSE/X EN; multi-path both orders, valid tab clean, one
localized error, modal WM_CLOSE ignored, dismiss keeps doc editable, Don't
Save exits 0 original unchanged; RU quick pass); earlier GUI QA for
keyboard/a11y, 49 languages (22/22 scenarios, 49/49 startup smoke, 19 layouts,
live switches), find wrap 28/28 passed; honest limit: native File→Open dialog
failure not automated (in-session message path covered by multi-path batch
error + structured-notice tests; body verified visually, not as UIA text
node); curated 18 owner screenshots staged in local `dist\screenshots-0.1.2\`
(tracked `docs/screenshots/` remain 0.1.1 until owner approval); `package.bat` local build
`dist\rustypad-0.1.2-x64.zip` **7,120,196 bytes**, SHA-256
`bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`
(`origin: local-build`, local-only, never catalog values); `addon-check.bat`
exit 0, Stage A PASS, Stages B/C `[----]` locally; M9 integration checks
(scripts parse, offline catalog fixtures incl. `-LegacyRemovalReviewed`,
isolated `--uninstall` exit 0 with real HKCU untouched, host patch rebased to
`bf12bb79` with apply check OK but full host compile/tests NOT run); fresh
upstream check (`main` `bf12bb79`, `addons.json` 34 entries, `rustypad` still
0.1.1, no settings/editor API, no old-host uninstall gate). **Owner steps
before release:** review; push `main`; tag `v0.1.2`; coordinate the legacy
`uninstall` hazard with the RustyFiles maintainer before adding
`"uninstall": "--uninstall"` to the catalog entry (unpatched hosts run the live
catalog's `uninstall` against installed 0.1.0/0.1.1); then the steps below
(real release, VirusTotal, `prepare-addon-entry.ps1`, catalog tests, public
HTTPS/real update verification, catalog PR).

- **Stage A — Local Add-on Ready**: local implementation, tests, isolated stand
  checks, local package (`origin: local-build`), documentation. rustypad 0.1.0
  passed this stage. **0.1.1 — Fixes and integration** (repository version
  0.1.1, released 2026-12-28; tag `v0.1.1` = `2f5f727` on `main`) passed local
  Stage A evidence: full `check.bat` passed; `cargo test --locked` reports
  **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6 `startup`, with
  **11 file-symlink test bodies skipped locally** on this non-admin machine
  (`--nocapture` prints 11 `SKIP ... Windows error 1314` lines), so **127
  tests actually executed** = 81 unit + 24 `file_io` + 16 `recovery` + 6
  `startup`; the 11 are not counted as verified locally, but the public CI and
  release `build` jobs passed `cargo test --locked` and the helper fails closed
  under `CI`/`GITHUB_ACTIONS`, so they did not skip there (inferred; raw CI
  logs require GitHub sign-in). `test-recovery-e2e.bat` 8/8; `package.bat`
  local build re-ran PASS after the README/screenshot refresh
  (`dist\rustypad-0.1.1-x64.zip`, 6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, built 2026-12-28T03:17:25Z, **local-only, never
  catalog values**; the earlier 6,579,007-byte `07595d81...f7f9967` candidate
  build is historical); `addon-check.bat` Stage A PASS (Stages B/C `[----]`
  locally because the public release metadata is not copied into `dist\`);
  live dialog checks; isolated stand with local update simulation; rewritten
  `prepare-addon-entry.ps1` offline-tested 93 PASS/0 FAIL (7 scenarios, PS 5.1
  + 7.7.1) before the real run exposed and fixed a verification-dir bug.
  Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
  BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale 0.1.0/0.2.0
  version/docs, LOW/NIT items); round 2 on the full candidate **APPROVE WITH
  FIXES** (no BLOCKER/HIGH; documentation/wording findings plus optional LOW
  fingerprint hardening); all findings addressed and final delta re-review
  confirmed before the local commit; no broader approval is claimed.
- **Stage B — Release Ready**: public GitHub repository exists, public CI has
  passed, and the official package was built by `.github/workflows/release.yml`
  from a `vX.Y.Z` tag and attached to that tag's GitHub Release by
  `github-actions[bot]` with real SHA-256/size metadata. **Done for 0.1.0
  (2026-12-27):** clean-history public repo `thebefast6239/rustypad`
  (`main` = tag `v0.1.0` = `31ceda6` at release time), CI run `52125419364`
  success, Release run `52125424062` both jobs success, release `v0.1.0`
  published with 4 assets (ZIP 6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`).
  **Done for 0.1.1 (2026-12-28):** tag `v0.1.1` =
  `2f5f72737cc555e216760d1d3a391a53a1496925` on `main` (local `main` is 3 docs
  commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed);
  public CI run `52206337057` success; release workflow
  run `52209788540` both jobs success; release `v0.1.1` (id `500278352`, name
  "rustypad 0.1.1", published 2026-12-28T02:55:24Z, author
  `github-actions[bot]`) has 4 assets all uploaded by `github-actions[bot]`:
  `rustypad-0.1.1-x64.zip` (6,575,782 bytes, SHA-256
  `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`),
  `rustypad-0.1.1-x64.zip.sha256` (89 bytes), `rustypad-256.png` (23,841 bytes)
  and `release-metadata.json` (626 bytes, `origin: github-actions`).
  `Cargo.lock` diff from `v0.1.0` is only the root `rustypad` version line;
  workflows are unchanged; only the four vetted pinned actions are used.
- **Stage C — Submission Ready**: install/Open/live look/Remove verified from
  the public HTTPS release, final catalog entry/patch generated from real CI
  metadata, upstream `cargo test -p rf-app --lib addons_page --locked` passed
  with the final entry (13 passed at `f93bce69` and `c34d2e7c`; earlier 13/13
  at `fc08c41`), PR text prepared. **Complete / accepted for 0.1.0:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit
  `c4f5c9542496a844658bcefc757f35142ab2d3de`; only `addons.json`, +27/-0), and
  `rustypad` 0.1.0 is listed in upstream `addons.json` as a community add-on
  marked **experimental** (24th of 25 entries at verified `main`
  `b7be8850`/`fc23e843`, last `dockplay`). Maintainer commit `471d0a4c`
  reformatted only whitespace and apostrophe escaping; parsed JSON is
  identical. `docs/ADDON_SUBMISSION.md` keeps the historical 0.1.0 record and
  the 0.1.1 catalog update section (release facts, merged PR #7111, checklist).
  **In progress for 0.1.1:** final catalog entry/patch **are** now generated
  from the real `v0.1.1` release by the fixed `prepare-addon-entry.ps1` (live
  run exit 0; `dist\addons-entry.json`, `dist\addons.json.new`, identical
  `dist\addons.json`, `dist\addons.patch`, `dist\PR_TITLE.txt`); the owner
  supplied the new VirusTotal link (hash matches the published ZIP), and
  upstream catalog tests with the updated entry **passed** (`addons_page` 13
  passed / 0 failed / 0 ignored, 2907 filtered out; `who_made_an_addon` 1
  passed / 0 failed / 0 ignored, 2919 filtered out; `.agent/upstream-rustyfiles`
  at `fc23e843` with `dist/addons.patch` applied; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md`). Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged**
  by maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352` = base parent `713e7158` + head
  `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; only `addons.json`, +9/-9; 0
  review comments, 0 review submissions, 1 issue comment). Maintainer comment
  2026-12-28T15:09:04Z confirmed reading the changes since 0.1.0 and that the
  ZIP matches its hash; the catalog now lists rustypad **0.1.1** (experimental)
  in Settings → Add-ons. The pre-merge PR CI run `52219521222` had failed
  overall only because of the pre-existing upstream `deny` job (build/test jobs
  passed; unrelated PR #7112 same pattern; exact cargo-deny log requires GitHub
  sign-in). Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut rule
  (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`; no impact
  on rustypad). Releases API was rate-limited (403) on this check; latest
  stable/prerelease not re-queried on 2026-12-29. Outstanding (Stage C
  post-merge): public HTTPS install/live look/Remove with the published 0.1.1
  package, and a real public 0.1.0 → 0.1.1 update (still untested; only local
  simulations exist). RustyFiles has no generic add-on
  Settings/editor contract; the "Use rustypad as the default text editor"
  integration is not implemented in 0.1.1 (manual workaround only; see
  `docs/INTEGRATION.md` §3.2).

Local builds and local simulations never count as official CI provenance.

## Principles

- The official catalog package is built by the repository's public GitHub
  Actions workflow from a `vX.Y.Z` tag and attached to that tag's GitHub Release
  by `github-actions[bot]`; it is never uploaded by hand.
- Only the owner pushes `main` and tags. Pushing `main` runs CI but never
  publishes a release. Pushing a `vX.Y.Z` tag triggers
  `.github/workflows/release.yml`.
- `scripts/package.ps1` uses the same staging layout for local testing, but its
  output is explicitly `origin: local-build` in `dist\package-manifest.json` and
  must not be used in `addons.json`.
- `scripts/prepare-addon-entry.ps1` accepts only a public GitHub Release whose
  author and asset uploader are `github-actions[bot]`, whose metadata says
  `origin: github-actions`, and whose downloaded ZIP matches the CI metadata,
  `.sha256` asset, size and structure.
- Binaries are **not code-signed**; do not claim code signing anywhere.

## Vetted GitHub Actions (verified 2026-12-27)

The workflows use only these four official GitHub actions pinned to commit
SHAs (verified against the GitHub API and each action's `action.yml` on
2026-12-27). No third-party actions and no repository secrets are used; the
only credential is the scoped `github.token` (plus the runner's runtime
artifact token used by `actions/download-artifact` for an artifact from the
same workflow run).

| Action | Tag | Commit SHA |
| --- | --- | --- |
| `actions/checkout` | v4.2.2 | `11bd71901bbe5b1630ceea73d27597364c9af683` |
| `actions/cache` | v4.2.3 | `5a3ec84eff668545956fd18022155c47e93e2684` |
| `actions/upload-artifact` | v7.0.2 | `cf430e030ddbb5b0abf93d22962f4752f3646cd9` |
| `actions/download-artifact` | v8.0.2 | `9000827ccba6bdab643e8b6fd33ac0654aef8333` |

`upload-artifact` v7.0.2 and `download-artifact` v8.0.2 are the node24 lines.
Changing a pin requires a separate reviewed change that re-verifies the SHA,
the action's inputs used here and its runtime; do not float to `@v4`/`@v7`
tags.

## Versioning and repository checks

- Version lives in `Cargo.toml` (`version = "0.1.1"` in the current repository),
  `Cargo.lock` root and `assets/windows/rustypad.rc` (`VERSIONINFO 0,1,1,0`);
  workspace/lock files are committed. Tag is `v` + version (`v0.1.1` after the
  owner pushes the prepared local commit; `v0.1.0` is historical).
- `release.yml` fails if the ref is not a tag, the tag is not `vX.Y.Z`, the
  `Cargo.toml` package name is not `rustypad`, the tag does not equal
  `v<version>`, or the checked-out `HEAD` differs from `GITHUB_SHA`.
- The tagged commit must be on `main`: the workflow asks the GitHub compare API
  for `GITHUB_SHA...main` and accepts only `ahead` (the commit is an ancestor
  of `main`) or `identical`; `behind`, `diverged` or an API error fails the
  run. It also asks `repos/<repo>/commits/<tag>` and requires the remote tag to
  resolve to `GITHUB_SHA`.
- `Cargo.lock` is checked by every `--locked` command and again after the
  package build: it must be tracked (`git ls-files --error-unmatch`),
  `git diff --exit-code HEAD -- Cargo.lock` must pass, `git status --porcelain
  --untracked-files=all -- Cargo.lock` must be empty, and its SHA-256 must equal
  the `CARGO_LOCK_SHA256` recorded before the build.
- rustypad has no self-updater; RustyFiles updates installed add-ons from the
  catalog entry's pinned version/URL/SHA-256/size.

## Workflow `.github/workflows/ci.yml`

- Trigger: `push` to `main` and `pull_request`. Top-level `permissions:
  contents: read`; concurrency cancels superseded runs; never publishes.
- Checkout uses `persist-credentials: false`.
- Installs pinned Rust 1.100.0 with rustfmt/clippy; caches Cargo registry, git,
  `target` and `~/.cargo-audit` with key suffix `audit-0.23.0` (restore keys
  stay broad; the version check below fixes any stale cached binary).
- Installs and verifies **pinned `cargo-audit` 0.23.0** (see "cargo-audit
  pin" below), then runs `cargo fmt --all -- --check`, `cargo check
  --all-targets --locked`, `cargo clippy --all-targets --locked -- -D
  warnings`, `cargo test --locked`, `cargo build --release --locked`,
  `cargo audit`.

## Workflow `.github/workflows/release.yml`

Trigger: `push` tags `v*.*.*` only. Top-level `permissions: contents: read`;
concurrency group `release-${{ github.ref_name }}` with
`cancel-in-progress: false`. The workflow has two jobs so that no job which
can write to the repository also runs repository code or holds persisted
checkout credentials.

### Job `build` (`permissions: contents: read`, `windows-latest`)

1. `actions/checkout` v4.2.2 with `persist-credentials: false` (the token is not
   stored in `.git/config`).
2. Install pinned Rust 1.100.0 with rustfmt/clippy/x86_64-pc-windows-msvc.
3. Restore cache for Cargo registry/git, `target` and `~/.cargo-audit`; key
   `...-release-x64-<Cargo.lock,rust-toolchain.toml hash>-audit-0.23.0`.
4. **Install and verify pinned `cargo-audit` 0.23.0** into `~/.cargo-audit`:
   if the cached binary exists, `cargo-audit.exe --version` must print exactly
   `cargo-audit 0.23.0`; otherwise the stale directory is removed,
   `cargo install cargo-audit --locked --version 0.23.0 --root ...` runs (exit
   code checked), the direct binary version check is repeated and the step
   fails unless it matches. The `bin` directory is appended to `GITHUB_PATH`.
5. Validate tag, version, commit, `Cargo.lock` and `main` relationship (this
   step alone gets `env: GH_TOKEN: ${{ github.token }}`; it has `contents:
   read` through the job):
   - tag regex `^v\d+\.\d+\.\d+$`, `GITHUB_REF_TYPE == tag`,
     `GITHUB_REF == refs/tags/<tag>`; tag values come from environment
     variables and are validated before they are used in API paths — no
     `${{ github.ref_name }}` expression is interpolated into scripts;
   - `Cargo.toml` package `rustypad`, version `X.Y.Z`, tag == `v<version>`;
   - `git rev-parse HEAD == GITHUB_SHA`;
   - `Cargo.lock` tracked; its SHA-256 is recorded as `CARGO_LOCK_SHA256`;
   - remote tag resolves to `GITHUB_SHA` via
     `gh api repos/<repo>/commits/<tag> --jq .sha`;
   - compare API `repos/<repo>/compare/<sha>...main` status is `ahead` or
     `identical` (fail on `behind`, `diverged` or API error);
   - writes `VERSION`, `RELEASE_RUN_URL` and `CARGO_LOCK_SHA256` to
     `GITHUB_ENV`.
6. `cargo fmt --all -- --check`, `cargo check --all-targets --locked`,
   `cargo clippy --all-targets --locked -- -D warnings`, `cargo test
   --locked`, `cargo audit` (the pinned binary is on `PATH` for later steps).
7. Run `scripts/package.ps1` with `RUSTYPAD_NO_PAUSE=1`: builds the release
   exe, stages `rustypad.exe` + README/LICENSE/THIRD_PARTY_NOTICES at ZIP root,
   verifies ZIP entry list (no nested folders, no source/debug files, MZ
   header), computes SHA-256 and exact size, copies `rustypad-256.png`,
   writes `package-manifest.json` (`origin: local-build`).
8. Verify `Cargo.lock` unchanged (tracked, `git diff --exit-code HEAD`,
   `git status --porcelain --untracked-files=all` empty, SHA-256 equals the
   recorded `CARGO_LOCK_SHA256`).
9. Create CI release metadata, release notes and a clean release bundle
   `dist/release-bundle` containing **exactly five files**:
   - `rustypad-<version>-x64.zip`
   - `rustypad-<version>-x64.zip.sha256`
   - `rustypad-256.png`
   - `release-metadata.json`
   - `release-notes.md`

   The step re-verifies the package hash/size against `package-manifest.json`,
   the `.sha256` line against the ZIP, the ZIP root entries (exactly
   `LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `rustypad.exe`, no nested
   paths, MZ header) and the 256×256 icon. It writes `release-metadata.json`
   with `schema: 1`, `origin: github-actions`, `repository`, `tag`, `version`,
   `commit`, `run_url`, `built_at`, `package_id: rustypad`,
   `executable: rustypad.exe`, `architecture: x64`,
   `target: x86_64-pc-windows-msvc`, `package_file`, `size`, `sha256`,
   `icon_file: rustypad-256.png`, then checks that the bundle contains only
   the five files and that the copied ZIP/hash file match the verified package.
10. Upload the bundle with `actions/upload-artifact` v7.0.2 as
    `rustypad-release-bundle` (`path: dist/release-bundle`,
    `if-no-files-found: error`).

### Job `publish` (`needs: build`, `permissions: contents: write` only, `windows-latest`)

No checkout and no `actions: read`: the job only downloads its own run's
artifact (through the runner's runtime artifact token), verifies the files
locally and talks to the GitHub Releases API with step-scoped `GH_TOKEN`.

1. `actions/download-artifact` v8.0.2: download `rustypad-release-bundle` into
   `release-bundle`.
2. **Verify downloaded bundle locally** — this step has no `GH_TOKEN` and only
   reads files:
   - tag regex `^v(\d+\.\d+\.\d+)$`, tag ref, repository and commit format;
     version is derived from the tag, not from the bundle itself;
   - `release-bundle` contains exactly the five expected file names and no
     directories;
   - `release-metadata.json` parses and matches: `schema == 1`,
     `origin == github-actions`, `repository == GITHUB_REPOSITORY`,
     `tag == GITHUB_REF_NAME`, `version`, `commit == GITHUB_SHA`,
     `run_url == <server>/<repo>/actions/runs/<run_id>`,
     `package_id == rustypad`, `executable == rustypad.exe`,
     `architecture == x64`, `target == x86_64-pc-windows-msvc`,
     `package_file`, `icon_file == rustypad-256.png`, `size > 0`,
     `sha256` is 64 lowercase hex characters, `built_at` has the expected UTC
     format;
   - ZIP length and SHA-256 equal the metadata; the `.sha256` file names the
     same ZIP and hash;
   - ZIP root entries are exactly `LICENSE`, `README.md`,
     `THIRD_PARTY_NOTICES.md`, `rustypad.exe`, with no nested paths and the
     `rustypad.exe` entry starts with the MZ header;
   - `rustypad-256.png` is 256×256; `release-notes.md` is not empty.

   Downloaded files and repository code are never executed.
3. **Create, verify and publish the release idempotently** (step-only
   `env: GH_TOKEN: ${{ github.token }}`):
   - recompute SHA-256 and size of the four release assets from the bundle and
     revalidate the tag regex;
   - verify the remote tag resolves to `GITHUB_SHA` (`gh api
     repos/<repo>/commits/<tag> --jq .sha`);
   - discover an existing release for the tag through GraphQL
     `repository(owner,name){release(tagName){databaseId isDraft}}`
     (REST `/releases/tags/<tag>` does not return drafts) and then fetch the
     release by id from REST `repos/<repo>/releases/<id>`;
   - **existing published release**: it must be authored by
     `github-actions[bot]`, have the same `tag_name`, `prerelease == false` and
     a non-empty `published_at`. It must contain exactly the four expected
     asset names; for each asset `state == uploaded`, uploader
     `github-actions[bot]`, size equal to the local bundle, digest equal to
     `sha256:<local sha256>` (if the API returns no digest, the exact asset is
     downloaded through the authenticated assets API and hashed instead), and
     `browser_download_url` equal to
     `https://github.com/<repo>/releases/download/<tag>/<name>`. When everything
     matches, the step prints the release URL and exits successfully **without
     any mutation**. Any mismatch or a release created by someone else fails
     the step without modifying the release;
   - **existing draft**: it must be authored by `github-actions[bot]` and have
     the same `tag_name` (otherwise fail without touching it). It is deleted by
     release id with `gh api -X DELETE repos/<repo>/releases/<id>` — this
     deletes only the draft release object, never the Git tag
     (`--cleanup-tag` is never used) — and then recreated;
   - **create draft**: `gh release create <tag> --repo <repo> --verify-tag
     --draft --title "rustypad <version>" --notes-file
     <bundle>/release-notes.md <4 asset paths>`;
   - **verify the draft before publishing**: rediscover it via GraphQL + REST
     and require `draft == true`, author `github-actions[bot]`, same tag,
     exactly four assets with the expected names, `state == uploaded`,
     uploader `github-actions[bot]`, size and digest (or download-and-hash
     fallback). Draft assets use draft/untagged download URLs, so the final
     public tag `browser_download_url` is verified only after publishing;
   - **publish**: `gh release edit <tag> --repo <repo> --draft=false`, then
     fetch `repos/<repo>/releases/tags/<tag>` and verify `draft == false`,
     `prerelease == false`, author `github-actions[bot]`, tag, non-empty
     `published_at`, the four assets again (name, size, digest/uploader,
     uploader, URL) and `html_url ==
     https://github.com/<repo>/releases/tag/<tag>`; print `html_url`.

The release has four release assets: `rustypad-<version>-x64.zip`,
`rustypad-<version>-x64.zip.sha256`, `rustypad-256.png` and
`release-metadata.json`. `release-notes.md` travels only inside the workflow
artifact and becomes the release body.

### Reruns, idempotency and failures

- Any failure stops the job. Failures before the package step leave no release;
  a failure after the draft was created leaves a draft owned by
  `github-actions[bot]`, which the next run replaces by id.
- **Full workflow rerun after a release is published fails closed.** "Re-run
  all jobs" rebuilds the ZIP from the same tag; ZIP bytes/timestamps differ,
  so the new SHA-256/size cannot match the already published release. The
  publish job detects the mismatch, reports it and does not modify the
  release. This is expected: do not delete the published release to "fix" a
  full rerun.
- **Publish-only rerun with the original artifact is a no-op.** Choosing
  "Re-run failed jobs" or re-running only the `publish` job downloads the same
  artifact from the original run, verifies it, finds the published release
  matching it exactly and exits successfully without changing anything.
- If the original run's artifact is no longer available (artifact retention
  expired), a publish-only rerun cannot download it; do not replace the
  published release with a rebuilt artifact.
- A release created by someone other than `github-actions[bot]`, a prerelease,
  an unexpected asset set or any digest/size/uploader/URL mismatch fails the
  job without mutation.
- Tags and published releases are never deleted by the workflow. Agents never
  run release, tag or push operations; the owner alone performs external
  publication actions.

## cargo-audit pin (CI and local owner scripts)

- Version **0.23.0** is pinned everywhere. The direct binary
  `cargo-audit.exe --version` prints `cargo-audit 0.23.0`; through Cargo,
  `cargo audit --version` prints `cargo-audit-audit 0.23.0`, so all scripts
  check the binary itself.
- CI (`ci.yml` and the `release.yml` build job) installs
  `cargo install cargo-audit --locked --version 0.23.0 --root ~/.cargo-audit`
  when the cached binary is missing or does not report exactly
  `cargo-audit 0.23.0`, and fails if the version is still wrong. Cache keys
  end in `audit-0.23.0`; restore keys stay broad so other caches can still be
  reused, and the version check reinstalls a stale binary.
- Local owner scripts: `scripts/common.ps1` defines
  `$RequiredCargoAuditVersion = '0.23.0'`, `Find-CargoAudit` prefers
  `%USERPROFILE%\.cargo\bin\cargo-audit.exe` and then `PATH`, and
  `Get-CargoAuditVersion` runs the binary's `--version` and returns only a
  `cargo-audit <version>` answer. `scripts/setup.ps1` compares the installed
  version and runs `cargo install cargo-audit --locked --version 0.23.0
  --force` when it is missing, different or undetermined, then re-checks.
  `scripts/check.ps1` runs `cargo audit` only with version 0.23.0 and marks the
  check failed (telling the owner to run `setup.bat`) otherwise.
- Current audit result (2026-12-29 local `check.bat` for the 0.1.2 candidate;
  same result as the 2026-12-28 0.1.1 release): exit 0, 0 vulnerabilities,
  two allowed warnings for unmaintained transitive crates `paste 1.0.15`
  (RUSTSEC-2024-0436) and `ttf-parser 0.25.1` (RUSTSEC-2026-0192) with no fixed
  versions. Bumping the pin is a separate reviewed change. Public CI has not
  run for 0.1.2.

### Verification status

**0.1.2 local release candidate (verified 2026-12-29; NOT public):**

- Version 0.1.2 (`Cargo.toml`, `Cargo.lock` root, Windows `VERSIONINFO`
  `0,1,2,0`; bump `4795261`; final code HEAD `73584a0`); local `main` not
  pushed; no tag/release/CI/catalog entry for 0.1.2. Latest public release and
  catalog listing remain 0.1.1 (facts below kept as history).
- Local checks: `check.bat` (`RUSTYPAD_NO_PAUSE=1`) exit 0 (fmt/check/clippy
  `-D warnings`/tests/debug+release builds/`cargo audit` 0.23.0 exit 0, 0
  vulnerabilities, two allowed warnings `paste 1.0.15`, `ttf-parser 0.25.1`);
  log `.agent/reports/0.1.2-final-check.log`. `cargo test --locked` reports
  **480 passed** = 355 lib + 17 `encodings` + 41 `file_io` + 10 `language` + 10
  `recent` + 16 `recovery` + 7 `session` + 8 `settings` + 11 `startup` + 5
  `theme_contrast`; `--nocapture` shows 11 `SKIP ... Windows error 1314` lines
  (469 executed locally). The 11 file-symlink bodies have not run in public CI
  for 0.1.2 yet.
- Local package: `package.bat` exit 0 (release build) —
  `dist\rustypad-0.1.2-x64.zip`, **7,120,196 bytes**, SHA-256
  `bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`,
  `.sha256` 89 bytes, `package-manifest.json`, `rustypad-256.png`; exe
  `VERSIONINFO` 0.1.2. **Local-only; never catalog values.** `addon-check.bat`
  exit 0: Stage A PASS, Stages B/C `[----]` locally (no public
  `release-metadata.json`; catalog entry is 0.1.1).
- **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): ALL
  PASS, no defects.** Final E2E (interactive desktop, not in `check.bat`/CI):
  tabs 11/11 (`E2E_TABS_OK`), recovery 11/11 (`E2E_RECOVERY_OK`), UI E2E
  25/25 (`E2E_UI_OK`, no flakes/retries, all processes stopped; earlier 25/25
  on `bd37eb3`, PS 5.1 ×2, `.bat`, PS 7.7.1). de-DE discard recheck 9/9
  (`Nicht jetzt | Löschen | Wiederherstellen`, `Löschen` == ButtonDelete; Not
  Now keeps snapshot/original; Löschen removes snapshot, original unchanged;
  fits at 125%; fr-FR `Supprimer` spot-check PASS; no missing glyphs).
  Startup/Open error real GUI checks 28/28: single missing path exits cleanly
  via Enter/Escape/OK/WM_CLOSE/X (EN); multi-path both orders (`missing valid`,
  `valid missing`, EN) open valid tab clean, one localized single-error dialog,
  WM_CLOSE ignored while modal, dismiss keeps doc editable (typed marker,
  exact snapshot, title `*valid.txt`), Don't Save exits 0 original unchanged;
  RU quick pass (`Не удалось открыть файл`/`ОК`, WM_CLOSE ignored, Escape
  dismisses, typing works, localized unsaved dialog, exit 0). Honest limit:
  native File→Open dialog failure not automated; in-session message path
  covered by multi-path batch error + structured-notice tests, body verified
  visually (not a UIA text node). Real GUI QA passed keyboard/a11y after fixes
  (Space key-up leak fixed `96d5b86`), 49 languages (22/22 look scenarios, live
  `de→fr→zh-Hans→ar→ru`, 19 layout sheets, 49/49 startup smoke), find
  narrow-scaled wrap 28/28, discard wording. Curated owner screenshots: 18 PNGs
  captured in QA evidence (`ui-verify-0.1.2-final-7c1e3b9a\owner-screens\`),
  staged for owner review in local gitignored `dist\screenshots-0.1.2\`;
  tracked `docs/screenshots/` remain 0.1.1 until approved.
- Integration/M9: scripts parse PS 5.1/7; `prepare-addon-entry.ps1` offline
  fixtures pass incl. `-LegacyRemovalReviewed` gate and preserved
  `locales.zh-Hans`; isolated `--uninstall` twice exit 0 without touching real
  HKCU; host patch rebased to `bf12bb79` (`64d4a40`) with apply check + rustfmt
  OK, full host compile/tests NOT run; fresh upstream check at `bf12bb79`
  (`addons.json` 145,025 B, 34 entries, `rustypad` index 23 unchanged 0.1.1
  with `locales.zh-Hans`, no `uninstall`; no generic settings/editor API; no
  upstream uninstall gate). Reports:
  `.agent/reports/0.1.2-pr-assessment.md`, `.agent/reports/0.1.2-final-check.log`,
  `.agent/reports/0.1.2-package.log`, `.agent/reports/0.1.2-m7-decision.md`.
- **Catalog rollout:** a 0.1.2 entry needs `"uninstall": "--uninstall"` because
  of opt-in `.txt` registration, but unpatched RustyFiles runs the live
  catalog's `uninstall` against whatever version is installed (0.1.0/0.1.1
  would open a window and be terminated after up to ~2 min). Coordinate with
  the maintainer before adding the field; never attach it to old releases.
  `scripts/prepare-addon-entry.ps1` offline fixtures pass with
  `-LegacyRemovalReviewed`; the live run requires a real public `v0.1.2`
  release (not available yet).

**0.1.1 public release (verified 2026-12-28; history):**

- **Public repository:** <https://github.com/thebefast6239/rustypad>; tag
  `v0.1.1` = `2f5f72737cc555e216760d1d3a391a53a1496925` on `origin/main`; local
  `main` is 3 docs commits ahead (`0168aa1`, `be6283e`, `b679e91`, not pushed).
- **CI run `52206337057`** (push `main`, `2f5f727`, attempt 1): **success**;
  job `161439591345` "Format, lint, test, build, audit (Windows x64)"
  2026-12-28T02:01:15Z–02:13:06Z; `Run tests` (`cargo test --locked`)
  02:04:06–02:06:34Z. Non-blocking annotation: Node.js 20 deprecation warning
  for pinned `actions/checkout` and `actions/cache` (forced to Node 24; both
  succeeded; do not re-pin) —
  <https://github.com/thebefast6239/rustypad/actions/runs/52206337057>.
- **Release run `52209788540`** (tag `v0.1.1`, `2f5f727`, attempt 1):
  **success**. `build` job `161450786533` "Test, package and create release
  bundle (read-only)" 02:29:03–02:54:56Z (Run tests 02:39:45–02:44:25Z; audit;
  package; `Cargo.lock` verified; artifact `rustypad-release-bundle`, 6,587,390
  bytes, digest
  `sha256:10a02cf20fda015467f6503b0635176f585848af2e2f04a63db452b1279e4ec9`);
  `publish` job `161460841190` "Publish verified release bundle (contents:
  write only)" 02:55:02–02:55:26Z —
  <https://github.com/thebefast6239/rustypad/actions/runs/52209788540>.
- **Release `v0.1.1`** (id `500278352`):
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1> — name
  "rustypad 0.1.1", published 2026-12-28T02:55:24Z, draft false, prerelease
  false, author `github-actions[bot]`, exactly 4 assets all uploaded by
  `github-actions[bot]`:
  - `rustypad-0.1.1-x64.zip` — 6,575,782 bytes, SHA-256
    `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`
  - `rustypad-0.1.1-x64.zip.sha256` — 89 bytes, digest
    `sha256:f9dd4f5db99016559b65fbedf22129acbf5d9323615dbfa3207880742b0b2b51`
  - `rustypad-256.png` — 23,841 bytes, digest
    `sha256:aa5542c408b17d4fd4d98f8b4f34b258ca31915812d3e132783550a4755ca9e4`
  - `release-metadata.json` — 626 bytes, digest
    `sha256:773fc9d2f38c90ac333e0c562eee7c39f6b6ecf4e1dc2fb96be71a4390b3168f`
- **Symlink tests in CI:** the helper `file_symlink_or_skip` in
  `tests/file_io.rs` (11 test bodies) asserts `CI`/`GITHUB_ACTIONS` are unset
  on Windows error 1314 and panics otherwise. GitHub Actions sets those
  variables, so the passing `cargo test --locked` in both the CI and release
  `build` jobs proves the 11 tests did not skip and ran there. Direct CI log
  text is not publicly accessible without GitHub sign-in (unauthenticated logs
  API returns 403; not bypassed) — this is inferred from the passing jobs, not
  read from the log. Locally they still skip (non-admin, error 1314).
- **VirusTotal:** owner supplied
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>;
  the hash path matches the published ZIP SHA-256. Agents cannot inspect the
  JS scan-results page; no verdict is claimed by agents.

**0.1.0 historical verification (2026-12-27):** verified live on the
clean-history public repository (only refs `main` + `v0.1.0`; 3 commits; no
owner guides anywhere in history):

- **CI run `52125419364`** (push `main`, `31ceda6`): **success**
  (14:49:36–15:15:27Z, job "Format, lint, test, build, audit (Windows x64)"),
  <https://github.com/thebefast6239/rustypad/actions/runs/52125419364>.
- **Release run `52125424062`** (tag `v0.1.0`, `31ceda6`): **success**.
  `build` job "Test, package and create release bundle (read-only)"
  (14:49:40–15:06:09Z) success; `publish` job "Publish verified release bundle
  (contents: write only)" (15:06:11–15:06:23Z) success —
  <https://github.com/thebefast6239/rustypad/actions/runs/52125424062>.
- **Release `v0.1.0`** (id `499676540`):
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> — published
  2026-12-27T15:06:22Z, draft false, prerelease false, author
  `github-actions[bot]`, target `main`, exactly 4 assets all uploaded by
  `github-actions[bot]`:
  - `rustypad-0.1.0-x64.zip` — 6,528,740 bytes, SHA-256
    `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`
  - `rustypad-0.1.0-x64.zip.sha256` — 89 bytes, digest
    `sha256:ea2c36442ff9f72de3b78fff52623143299021a3ac83ea0b35a8a71e15ed7dc5`
  - `rustypad-256.png` — 6,969 bytes, digest
    `sha256:592ba3a772047816f588a735c3393d3710d2aa083f33456eac89ea5693a0b7a2`
  - `release-metadata.json` — 626 bytes, digest
    `sha256:21c04b0ab8b97820a9a8575441b080d7d55ea464e1a73d2b3cbbb4e07d0340f5`

The `publish` draft-URL check bug found on the earlier pre-clean run was fixed
in `3d5cb91` and **confirmed live** on this clean-history run: the draft is
verified without public tag URLs, public download URLs are verified only after
publishing, and the four assets were re-verified as `github-actions[bot]`.
Old pre-clean runs (`52118822362`/`52118855807`) are historical only, not
provenance. Local mocked-`gh` scenarios, YAML/AST checks and the temp-dir
bundle run remain valid local evidence, not a replacement for this run. The
real-process recovery check (`test-recovery-e2e.bat`) passed 8/8 locally on
2026-12-27 (see its section below; also passed 8/8 on 2026-12-28 for the 0.1.1
release). Post-release commits after `31ceda6` (script fixes `0635357`,
`073a5c4`, docs `2f50c1d`, `d674dd6`, `50229b4` and the 0.1.1 review/release
commits) were **not** in the published 0.1.0 archive; they are now included in
the published 0.1.1 release (`v0.1.1` = `2f5f727`).

## Preparing the catalog entry (from the public release)

Run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\prepare-addon-entry.ps1
```

The script (fixed in `0635357`, CRLF-safe for Windows PowerShell 5.1 +
`core.autocrlf=true`: passes `git -c core.autocrlf=false`, temporarily relaxes
EAP around native git calls and checks `$LASTEXITCODE` explicitly; remote
`git remote get-url` hardened too; and in `073a5c4`, single backslashes in the
generated `description`/`usage` paths; **rewritten in 0.1.1**, with the
real-run `git init` verification-dir fix)
resolves the repository from `-Repository owner/repo` or
`git remote get-url origin`, computes the tag from `Cargo.toml`, queries the
public GitHub Releases API, and verifies (and in 0.1.1 the patch-apply
verification runs in a `git init`-ed temporary directory; a non-zero exit or
`Skipped patch` fails the script):

- release is published (not draft/prerelease), `tag_name == vX.Y.Z`, author
  login `github-actions[bot]`;
- assets exist with expected names and `browser_download_url` exactly
  `https://github.com/<repo>/releases/download/v<version>/<asset>`;
- each asset uploader login is `github-actions[bot]`;
- `release-metadata.json` has `origin: github-actions`, matching repository, tag,
  version, package_file, 40-hex commit, run_url and 64-hex sha256, size > 0;
- downloaded ZIP size equals metadata size and GitHub asset size; computed
  SHA-256 equals metadata and `.sha256` asset; the ZIP contains **exactly the
  four expected root names** (`LICENSE`, `README.md`, `THIRD_PARTY_NOTICES.md`,
  `rustypad.exe`) — no nested, extra, missing or personal files — and
  `rustypad.exe` starts with the MZ signature; `rustypad-256.png` is 256×256;
- **0.1.1 replace-in-place behavior:** upstream `addons.json` is fetched, must
  contain **exactly one** `rustypad` entry, and only that entry is updated:
  `version`, `files.x64.url`/`sha256`/`size`, plus the release `icon` URL and
  version-tag `screenshots` URLs when they use the same repository release
  layout. Unrelated entries, formatting, key order and other fields (`id`,
  `name`, `license`, `by`, `author`, `experimental`, `source`, `summary`,
  `description`, `usage`, `locales`, extra fields) are preserved. The script
  validates parsed semantics and byte identity outside the entry, writes
  `dist\addons-entry.json` (exact updated entry slice), `dist\addons.json.new`
  and `dist\addons.patch`, checks that patch lines stay inside the entry and
  that `git apply --check` + `git apply` produce byte-identical output, and
  fails on a missing/duplicate entry or an already up-to-date catalog. The
  optional `-UpstreamAddonsPath` parameter exists **only** for offline
  patch-generation verification; release provenance still requires the public
  GitHub release. **0.1.2 addition:** the script requires
  `-LegacyRemovalReviewed` before it will insert `"uninstall": "--uninstall"`
  for a release newer than 0.1.1; use it only after the maintainer
  coordination described above. Offline fixtures for 0.1.2 (new entry with
  the gate, update without gate, preserved `locales.zh-Hans`, negative cases)
  passed in PS 5.1 and 7.7.1 on 2026-12-29; no live run exists yet because
  there is no public 0.1.2 release.

If any check fails, the script exits with an error and writes no catalog entry;
never substitute local built hashes or fake URLs. The stale 0.1.0 artifacts
that were in `dist\` have been overwritten by the 0.1.1 generation below.

**0.1.1 offline verification of the rewrite (before the real run):** temporary
mock release values against the audit's upstream `addons.json` gave **93 PASS /
0 FAIL across 7 scenarios** under Windows PowerShell 5.1 and PowerShell 7.7.1
(valid in-place update with count/index/other entries/byte identity/patch
apply; missing entry fail; duplicate fail; extra fields/locale/arm64
preserved; already up to date fail; malformed JSON fail; temp artifacts
cleaned; no fake data left in `dist`). No offline test harness exists in the
repository after the real-run fix.

**0.1.1 real run (2026-12-28):** the first real run against the public
`v0.1.1` release failed because the patch-apply verification ran `git apply`
inside the project worktree and silently skipped the patch; the script was
fixed (`+26/-4`: the temporary verify directory is `git init --quiet`-ed, a
non-zero exit fails, and `Skipped patch` is rejected). The live run
(`powershell -NoProfile -ExecutionPolicy Bypass -File
scripts\prepare-addon-entry.ps1`) then exited 0, verifying the public release
author/uploaders/assets, metadata, downloaded ZIP size 6,575,782 / SHA-256
`dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e` / root
files / MZ / icon, and replacing the existing entry in place. Generated
gitignored artifacts (UTF-8 no BOM, LF):
- `dist\addons-entry.json` — 2,498 bytes, SHA-256
  `A41A8FBE459C2D5111C1758A49A593F5237AF3ECC7D96DB212D94A722C50F3AB`
- `dist\addons.json.new` and identical `dist\addons.json` — 91,383 bytes,
  SHA-256 `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`;
  25 entries, `rustypad` index 23, only entry 23 differs (byte-identical
  outside it)
- `dist\addons.patch` — 3,457 bytes, SHA-256
  `6EDC110DFA40E7BE6B7A3C2FEADE390D8CA04104007D7564D50FFC800894F47D`, 42 lines,
  hunks `@@ -793,7 +793,7 @@` and `@@ -801,20 +801,20 @@`; applies cleanly
  outside any Git repo with `-c core.autocrlf=false` and reproduces
  `dist\addons.json.new` byte-identically (local Git here has
  `core.autocrlf=true`: use the full `dist\addons.json` or `git -c
  core.autocrlf=false apply`)
- `dist\PR_TITLE.txt` — `rustypad in the add-on list is 0.1.1`; `dist\PR_BODY.md`
  prepared by the orchestrator.

Updated entry: `version` `0.1.1`, `files.x64` URL
`https://github.com/thebefast6239/rustypad/releases/download/v0.1.1/rustypad-0.1.1-x64.zip`,
SHA-256 `dafd1863...0a1c6e`, size `6575782`, icon
`.../releases/download/v0.1.1/rustypad-256.png`, 4 screenshots raw `v0.1.1`;
`summary`/`description`/`usage` and other fields preserved. VirusTotal link for
the new ZIP (owner-supplied; hash matches the published ZIP; agents cannot
inspect the JS scan-results page):
<https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>.

**Historical 0.1.0 result (2026-12-27, final regenerated artifacts with fixes
`0635357` + `073a5c4`; the old script appended the first entry — these artifacts
are stale for 0.1.1):** plain invocation exit 0 against
<https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0>, generating
deterministic local/gitignored artifacts (not committed):
`dist\addons-entry.json` 2,699 B (SHA-256
`f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`; parsed
`description`/`usage` use single backslashes `%APPDATA%\rustypad`,
`%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON normal
`\\` escapes), `dist\addons.patch` 3,165 B (SHA-256
`ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
`dist\addons.json.new` 90,073 B (SHA-256
`b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24 entries:
23 upstream unchanged + `rustypad` appended last). Upstream `main` advanced
during catalog verification: `addons.json` at `f93bce69` (unchanged at
`c34d2e7c`) is 87,291 B, SHA-256
`7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, 23
entries, last `rusty-rdc` (new since the `fc08c41` audit: `mrpicker`,
`rusty-rdc`); the patch appends `rustypad` after `rusty-rdc`; `git apply
--check` + `git apply` in temp clones exit 0 at both commits and produce a file
byte-identical to `dist\addons.json.new`, with all old 23 entries unchanged.
That patch was merged as PR #7018 (2026-12-27T21:05:44Z; entry reformatted
only in `471d0a4c`); for the next version the script needs the replace-entry
mode described above.
The files in `docs/addons-entry.template.json` /
`docs/upstream-addons.patch.template` are kept only because `addon-check.ps1`
requires them; they are historical placeholders, not submittable (see
"Templates and files" below).
`addon-check.bat`'s Stage B/C section additionally expects
`dist\release-metadata.json` (the public release's metadata) and a
`dist\rustypad-0.1.0-x64.zip`/`.sha256` matching the CI hash/size; copying the
public release assets into gitignored `dist\` makes that optional local report
show PASS (the local-build ZIP differs and remains local only).

PR #7018 carried this generated entry and was merged by `gelenmedya` on
2026-12-27T21:05:44Z (merge commit `c4f5c954`); rustypad 0.1.0 is listed as
experimental (24th of 25 entries at verified `main` `b7be8850`, last
`dockplay`). Maintainer commit `471d0a4c` reformatted the entry's whitespace and
apostrophes only (semantic JSON identical).

## Updating the listed add-on for 0.1.2 (pending owner; after public release and uninstall coordination)

Not started externally: no tag `v0.1.2`, public release, VirusTotal link,
catalog entry or PR exists. Ordered owner steps (details in
`.agent/reports/0.1.2-pr-assessment.md`):

1. Owner review and local commit/acceptance; push local `main`.
2. Tag `v0.1.2` → GitHub Actions `release.yml` builds/tests/audits and publishes
   the official ZIP (4 assets, `github-actions[bot]`). Use the released ZIP's
   SHA-256/size; never local `dist\` values.
3. Decide the `uninstall` question with the maintainer first (no upstream gate
   on `bf12bb79`): agree an upstream version gate or rollout order before the
   live catalog entry adds `"uninstall": "--uninstall"`. Until then a 0.1.2
   catalog entry with `uninstall` is blocked; do not silently add it or ship an
   entry that violates rule 5 without agreement.
4. Run `prepare-addon-entry.ps1` against the real `v0.1.2` release (offline
   fixtures already pass; use `-LegacyRemovalReviewed` only after step 3).
   It replaces the existing entry in place, preserves unrelated entries/fields
   (including existing `locales.zh-Hans`), and verifies patch apply/byte
   equality.
5. Owner supplies a new VirusTotal link for the 0.1.2 ZIP; run upstream catalog
   tests on a fresh RustyFiles checkout with the updated `addons.json`; verify
   public HTTPS install/Open/live look/Remove and a real public 0.1.1 → 0.1.2
   update in an isolated stand.
6. Open the catalog PR titled `rustypad in the add-on list is 0.1.2` with the
   tried/not-tried list and VirusTotal link.

## Updating the listed add-on for 0.1.1 (release done; PR #7111 merged; catalog lists 0.1.1 — history)

Status (2026-12-29): version is `0.1.1` in `Cargo.toml`, `Cargo.lock` root and
`assets/windows/rustypad.rc`. The COM file-dialog/picker work and
symlink-aware/`ReplaceFileW` save safety plus review fixes are in the published
`v0.1.1` release (tag `v0.1.1` = `2f5f727` on `main`; local `main` is 3 docs
commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed; no
agent push; public CI run `52206337057` success; release workflow run
`52209788540` both jobs success; release id `500278352`, published
2026-12-28T02:55:24Z, 4 assets by `github-actions[bot]`; ZIP 6,575,782 bytes,
SHA-256 `dafd1863...0a1c6e`). Full local `check.bat` (`RUSTYPAD_NO_PAUSE=1`)
passed: `cargo test --locked` reports **138 passed** = 81 unit + 35 `file_io` +
16 `recovery` + 6 `startup`; `--nocapture` prints **11 `SKIP ... Windows error
1314`** lines, so **127 tests actually executed** locally; the 11 file-symlink
bodies are not verified locally, but the passing CI/release test jobs mean they
ran there (the helper fails closed under `CI`/`GITHUB_ACTIONS`; inferred
because raw CI logs require GitHub sign-in). Audit 0.23.0 exit 0 (0
vulnerabilities, two allowed warnings); `test-recovery-e2e.bat` 8/8.
Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale 0.1.0/0.2.0
version/docs, LOW/NIT items); round 2 on the full candidate **APPROVE WITH
FIXES** (no BLOCKER/HIGH; documentation/wording findings plus optional LOW
fingerprint hardening); all findings addressed and final delta re-review
confirmed before the local commit; no broader approval is claimed.
`scripts/prepare-addon-entry.ps1` was fixed during the real run and its live
run exited 0 against the public `v0.1.1` release, generating the updated entry
and patch in gitignored `dist\` (see the section above). The owner supplied the
new VirusTotal link for the published ZIP
(<https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>;
hash matches; verdict not inspected by agents). The RustyFiles catalog now
lists **0.1.1** (experimental); upstream catalog tests with the updated entry
passed (13/13 `addons_page`, 1/1 `who_made_an_addon`); catalog PR
[#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was **merged** by
maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
`9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9); the
pre-merge PR CI run `52219521222` overall failure was only the pre-existing
upstream `deny` job (the 5 build/test jobs passed). Owner steps are also in the
local Russian `OWNER_GUIDE.md`.

1. **Done:** `main` pushed, public CI run `52206337057` green on `2f5f727`, tag
   `v0.1.1` pushed, release workflow run `52209788540` both jobs green,
   release `v0.1.1` (id `500278352`, name "rustypad 0.1.1") published by
   `github-actions[bot]` with exactly four assets all uploaded by
   `github-actions[bot]` (`rustypad-0.1.1-x64.zip` 6,575,782 bytes SHA-256
   `dafd1863...0a1c6e`, `.sha256` 89 bytes, `rustypad-256.png` 23,841 bytes,
   `release-metadata.json` 626 bytes `origin: github-actions`).
2. **Done:** owner uploaded the published ZIP to VirusTotal and supplied the
   link above; `scripts\prepare-addon-entry.ps1` live run exit 0 generated
   `dist\addons-entry.json` (2,498 B), `dist\addons.json.new` and identical
   `dist\addons.json` (91,383 B, 25 entries, `rustypad` index 23, only that
   entry differs), `dist\addons.patch` (3,457 B), `dist\PR_TITLE.txt`,
   `dist\PR_BODY.md`. The local package hash/size
   (`dist\rustypad-0.1.1-x64.zip`, 6,579,126 bytes, SHA-256
   `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`) is
   **not** the release value and never goes into the catalog; the earlier
   6,579,007-byte `07595d81...f7f9967` build is historical.
3. **Done:** upstream catalog tests in a separate clone `.agent/upstream-rustyfiles`
   at `fc23e843` with `dist/addons.patch` applied via `git -c
   core.autocrlf=false apply` (working tree only `M addons.json`; 91,383 bytes,
   SHA-256 `A8D7EE08...3A054`, byte-identical to `dist/addons.json.new`):
   `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0
   failed, 0 ignored** (2907 filtered out); `cargo test -p rf-app --lib
   who_made_an_addon --locked` exit 0 — **1 passed, 0 failed, 0 ignored** (2919
   filtered out); warnings pre-existing upstream only; evidence
   `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
   `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`.
4. **Done:** catalog PR
   [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) merged by
   maintainer `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
   `9af801044d017ae152193ebc77310580fc39a352` = base `713e7158` + head
   `5627d0a4081a8ceda9063e9bba89e826ce5f38a3`; opened 2026-12-28T03:48:11Z;
   only `addons.json` changed, +9/-9; 0 review comments, 0 review submissions,
   1 issue comment). Maintainer comment 2026-12-28T15:09:04Z: "Merged, thank
   you. I read the changes since 0.1.0 and the zip matches the hash. It's in
   Settings > Add-ons now." The catalog now lists 0.1.1 (experimental); the
   entry equals `dist/addons-entry.json`. The pre-merge PR CI run
   `52219521222` overall failure was only the pre-existing upstream `deny` job
   (`check-linux`, `build-arm64`, `check-linux-app`, `test` and `build`
   passed; unrelated PR #7112 same pattern; exact cargo-deny log requires
   GitHub sign-in).
5. **Pending post-merge verification:** verify a **real public 0.1.0 → 0.1.1
   update** and public HTTPS install/Open/live look/Remove with the published
   0.1.1 package in an isolated stand (`test-addon.bat` / `-PublicEntry` with the
   updated entry); the 2026-12-28 local stand update used the local ZIP and is a
   local simulation only. Also complete owner manual checks
   (`docs/MANUAL_TESTING.md`: full interactive `test-addon-lifecycle.bat`, DPI
   125/150%, physical Cyrillic/IME, forced GPU/old-Windows fallback, owner
   visual review, ARM64).
6. Do not merge/replace the `v0.1.0` release; do not full-rerun `release.yml`
   after publishing; keep `v0.1.0` and `v0.1.1` immutable; agents never push,
   tag, open PRs or contact the maintainer. Local `main` is 3 docs commits ahead
   of `origin/main` (`0168aa1`, `be6283e`, `b679e91`); no agent push.

## Testing the public release

- Local isolated stand (local manifest, not the public release):
  `test-addon.bat` copies the installed RustyFiles into `dist\test-addon`,
  creates isolated configs, writes a local manifest pointing at the local ZIP,
  and launches with
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_ADDONS_MANIFEST`,
  `RUSTYFILES_MULTI_INSTANCE=1`, `RUSTYPAD_CONFIG_DIR`.
- Owner-guided lifecycle check (Remove and local Update simulation):
  `test-addon-lifecycle.bat` (see the next section). It is a **local isolated
  simulation** and does not replace the public HTTPS verification.
- Local real-process recovery check: `test-recovery-e2e.bat` drives the built
  `rustypad.exe` through Win32 window messages in an isolated temporary config
  (see "Local real-process recovery check" below). It is a local developer/QA
  check and is not part of `check.bat` or CI.
- **0.1.1 local-fixture isolated stand (2026-12-28; local build, not the
  published 0.1.1 package):** public v0.1.0 install via the public HTTPS entry,
  Open with unsaved text/snapshot; **local update simulation** 0.1.0 → 0.1.1
  using `dist\rustypad-0.1.1-x64.zip` (local build) via a local manifest
  (`installed.json` 0.1.1, old 0.1.0 folder removed, `settings.json` bytes and
  recovery snapshot preserved, new exe present); Open 0.1.1 with recovery offer
  and restore; Remove while 0.1.1 ran with unsaved text (process ended, add-on
  folder removed, settings/recovery preserved); standalone extracted 0.1.1
  restore + Unicode/space file save; live `look.json` follow after update in the
  standard add-on layout (dark sampled 27,27,27 → light 255,255,255 within
  ~1.3 s without `RUSTYFILES_LOOK`). This was automated custom tooling in
  ignored `.agent/`, not `test-addon-lifecycle.bat`, and not a verified public
  update. A real **public 0.1.0 → public 0.1.1 update** with the published
  release, and public HTTPS install/Open/live look/Remove with the published
  0.1.1 package, still need checking now that 0.1.1 is published.
- Public HTTPS release: after `dist\addons-entry.json` exists run
  `scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`.
  That uses the real release URL/SHA-256/size in the isolated test copy.
  **Not yet run for the published `v0.1.1` release** (the 0.1.1 entry/patch
  exist in `dist\`; the 2026-12-28 stand used a local build). **Verified
  2026-12-27** against the published `v0.1.0` release (isolated copy
  of installed RustyFiles `1.3.5-nightly.20261225.g71619f2` under
  `dist\test-addon`, isolated configs, main RustyFiles untouched; ignored
  evidence `.agent/reports/addon-public-https-verification.md`):
  - Install via real Settings → Add-ons card (Community · thebefast6239,
    Experimental, Windows): RustyFiles downloaded the ZIP from the public HTTPS
    release, checked SHA-256 against the entry and fetched the logo; installed
    exactly `rustypad.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`;
    `installed.json` `{"version":"0.1.0","exe":"rustypad.exe"}`; card showed
    "Installed 0.1.0", 4 screenshots loaded, "v0.1.0 MIT 6.5 MB".
  - Open: launched with `--theme system --lang system` and `RUSTYFILES_LOOK`;
    dark look.json (theme dark, material mica, accent `#4CC2FF`), English UI;
    typed `Public HTTPS release check: unsaved text ✓` via WM_CHAR → title
    `*Untitled - rustypad`, status Modified, recovery snapshot written (UTF-8 ✓
    preserved).
  - Live look: isolated `addons\look.json` changed dark/mica → light/solid →
    dark/mica; running rustypad switched live within ~1 s each time, preserving
    unsaved text.
  - Remove while rustypad had unsaved text: RustyFiles waited/terminated
    rustypad (window gone ~5 s), UI returned to `Install`, recovery snapshot
    preserved outside the add-on folder. Upstream nuance observed: two
    runtime-locked files (`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in
    the add-on folder on disk after remove because the process was exiting; not
    a data-safety issue.
  - Standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR`: "Unsaved text
    recovered" dialog; Enter/Restore restored the exact text as a new modified
    untitled document; handoff wrote the new-PID snapshot then removed the old
    source snapshot (single record).
  - **Not tested:** a real version-to-version update through a second public
    release (only local same-bytes simulations and the 2026-12-28 stand update
    with a local 0.1.1 ZIP; the real public 0.1.0 → 0.1.1 update has not been
    run yet); the full interactive `test-addon-lifecycle.bat` remains
    owner-manual.
- Catalog test: in a separate clone of RustyFiles with the final entry applied
  to `addons.json`, run `cargo test -p rf-app --lib addons_page`. **Verified
  2026-12-27 before the merge with the FINAL regenerated artifacts** at
  upstream `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (temp shallow clones,
  `dist\addons.patch` applied: only `addons.json` changed, bytes =
  `dist\addons.json.new`; 23 existing entries unchanged, 24 total): `cargo test
  -p rf-app --lib addons_page --locked` exit 0 at both — **13 passed, 0 failed,
  0 ignored** (2889 filtered out at `f93bce69`, compile 10m45s; 2892 at
  `c34d2e7c`); supplementary `cargo test -p rf-app --lib who_made_an_addon
  --locked` 1 passed at both; warnings were pre-existing upstream only; temp
  clones deleted. Earlier at `fc08c41` with the previous wording revision:
  13/13 (2879 filtered out; historical). These tests are generic catalog/list/
  search/logo/locale checks and do not assert rustypad-specific URL/SHA-256/
  size. PR #7018 was merged 2026-12-27T21:05:44Z. **0.1.1 catalog tests passed
  (2026-12-28):** in `.agent/upstream-rustyfiles` at `fc23e843` with
  `dist/addons.patch` applied via `git -c core.autocrlf=false apply` (working
  tree only `M addons.json`; 91,383 bytes, SHA-256
  `A8D7EE08...3A054`, byte-identical to `dist/addons.json.new`),
  `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0
  failed, 0 ignored** (2907 filtered out), `who_made_an_addon --locked` exit 0 —
  **1 passed, 0 failed, 0 ignored** (2919 filtered out); warnings pre-existing
  upstream only; evidence `.agent/reports/upstream-catalog-tests-0.1.1.md`,
  logs `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`.
  Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was
  merged 2026-12-28T15:08:44Z by `gelenmedya` (merge commit `9af80104`; only
  `addons.json`, +9/-9; catalog now lists 0.1.1). Fresh upstream check
  2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237); `addons.json` 107,547
  bytes, SHA-256 `F4E9AA72...25528548`, 29 entries, `rustypad` still index 23
  (last `rustytree`), entry equal to `dist/addons-entry.json`; `docs/addons.md`
  gained the Start-menu shortcut rule (no impact on rustypad); releases API
  rate-limited (403), latest stable/prerelease not re-queried on 2026-12-29.

## Local lifecycle check (`test-addon-lifecycle.bat`)

`scripts\test-addon-lifecycle.ps1` (run through the root
`test-addon-lifecycle.bat`, double-click friendly, Windows PowerShell 5.1
compatible) is a semi-automated verifier for the Remove and Update scenarios.
It works **only** inside `dist\test-addon`: it copies the installed RustyFiles
into an isolated stand with its own `rustyfiles-config`, `rustypad-config`,
manifest and environment variables, and never touches the main RustyFiles
installation/settings or the real rustypad settings. It stops only processes
whose path lies under `dist\test-addon`.

Usage:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-addon-lifecycle.ps1
```

Options: `-SkipPackage` (reuse `dist\rustypad-<version>-x64.zip`),
`-SkipRecoveryCheck`, `-TimeoutSeconds 120` (wait limit per step; the script
polls and prints a reminder every 20 seconds), `-RustyFilesExe <path>` (or the
`RUSTYFILES_EXE` environment variable). `RUSTYPAD_NO_PAUSE=1` skips only the
final "press Enter" pause; the script still waits for the owner's clicks in
the isolated RustyFiles window.

Phases:

1. **Preparation**: builds the local package with `package.ps1` unless
   `-SkipPackage`; verifies the local ZIP hash/size; copies RustyFiles to
   `dist\test-addon\rustyfiles-copy`; writes the single local manifest
   `dist\test-addon\addons.json` (the only test manifest file; there is no
   second manifest) with the `Cargo.toml` version (currently 0.1.2); makes a
   byte-identical copy named for the next patch version (currently
   `rustypad-0.1.3-x64.zip` for the 0.1.2 → 0.1.3 local simulation; previously
   `rustypad-0.1.2-x64.zip` for 0.1.1 → 0.1.2 and `rustypad-0.1.1-x64.zip` when
   the version was 0.1.0) in `dist\test-addon\lifecycle\`, clearly labelled as a
   **local update simulation** (Phase 5 rewrites the same manifest file to that
   next version pointing at the copy with the same hash/size); extracts
   `rustypad.exe` from the local ZIP into
   `dist\test-addon\lifecycle\standalone\` for the standalone recovery check.
2. **Install, Open and unsaved text**: launches the isolated RustyFiles copy and
   polls for `installed.json` under the isolated `addons\rustypad`, the
   executable `addons\rustypad\<version>\rustypad.exe`, `addons\look.json`
   (valid JSON), a rustypad process whose path is that executable, a recovery
   snapshot `recovery-<pid>-<stamp>.json` in the isolated
   `rustypad-config\recovery` (valid layout version 1, matching pid, non-empty
   `text`; the text itself is never printed) and that settings/recovery live
   outside the add-on folder.
3. **Remove with unsaved text**: asks the owner to click Remove while rustypad
   shows typed unsaved text; polls until `addons\rustypad` is gone, checks that
   processes from that folder exited (30 s), that `addons\look.json` remains,
   and that the isolated recovery snapshot and `settings.json` state (absent =
   default, or valid JSON) are preserved.
4. **Standalone recovery (optional, `-SkipRecoveryCheck` skips it)**: starts the
   extracted `rustypad.exe` with only the isolated `RUSTYPAD_CONFIG_DIR`
   (`RUSTYFILES_LOOK` and RustyFiles variables removed), asks the owner to
   press Restore, and verifies the new snapshot for the standalone process has
   the same text as the snapshot saved before Remove and that the original
   snapshot was removed; then stops only that stand process. Its new snapshot
   (for the restored modified untitled document) is kept in the isolated
   recovery folder on purpose, so later checks can prove it survives the
   update.
5. **Local Update simulation**: reinstalls the current Cargo version (currently
   `0.1.1`; previously `0.1.0`) from the local manifest, opens it, records the
   recovery snapshot for the new process, switches the isolated manifest (the
   same `dist\test-addon\addons.json` file) to the next-version copy (currently
   `0.1.2`; previously `0.1.1`) and asks the owner to Refresh and Update.
   **Recovery-dialog caveat:** because Phase 4 left its standalone snapshot in
   the isolated recovery folder, opening the current version again (Step B)
   shows the "Unsaved text recovered" dialog for that older snapshot. The
   script prints a prominent warning before Step A and in Step B: press **Not
   Now (Escape)** — do **not** press Restore (Enter) or Discard, because either
   consumes/deletes the kept snapshot and makes the "other recovery snapshots
   preserved" check fail (the failure message explains this and asks to rerun
   the scenario). The same "Not Now (Escape)" reminder is printed for the
   optional Open of the next version in Step E.
   Checks: `installed.json` version equals the next version,
   `addons\rustypad\<next>\rustypad.exe` byte-identical to the current-version
   executable from the local package, the old version folder removed when no
   old process is running (otherwise a note that a running old instance may
   keep its folder until its window is closed, which is upstream RustyFiles
   behaviour), `look.json` intact, the recorded recovery snapshot and settings
   preserved, and optionally that Open launches the next version from its own
   folder.
6. **Cleanup and summary**: stops only processes under `dist\test-addon`,
   prints PASS/FAIL/NOTE results, writes `dist\test-addon\lifecycle-report.json`
   (`origin: local-simulation`, summary counts and every check; document text
   is never included) and exits non-zero if any check failed.

The simulated update is the same bytes as the local package under the next
patch version label; it tests RustyFiles' update mechanism and rustypad's data
preservation locally, not a real release-to-release upgrade. The public HTTPS
install/Open/live look/Remove + recovery check was verified for 0.1.0 on
2026-12-27 (see "Testing the public release" above); the 2026-12-28 0.1.1
local-fixture stand used custom automation covering the equivalent public 0.1.0
install, local update simulation to the local 0.1.1 ZIP, Remove,
standalone/restore and look follow. A real version-to-version update through
two public releases is still untested (now that `v0.1.1` is published, the
public 0.1.0 → 0.1.1 update with the published release is the next real
version-to-version test), and this full interactive owner-click flow has not
been run end to end yet.

## Local real-process recovery check (`test-recovery-e2e.bat`)

`scripts\test-recovery-e2e.ps1` (run through the root `test-recovery-e2e.bat`,
Windows PowerShell 5.1+ compatible, ASCII-only source) is an automated
end-to-end check of rustypad's local recovery behavior against a real
rustypad process. It drives the real window with Win32 `PostMessageW` window
messages (`WM_CHAR` text input and Enter/`VK_RETURN` for the recovery dialog's
Restore action), so it requires an interactive Windows desktop session. It is
**not** a substitute for manual GUI review (see the owner's local manual
checklist) and is not part of `check.bat` or CI.

Usage:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-recovery-e2e.ps1
```

- Default executable: `target\release\rustypad.exe`. If that default file is
  missing, the script first runs `cargo build --release --locked`; `-Exe <path>`
  tests another build (a missing explicit path fails without building).
  Rebuild the release executable after changing `src/` so the check exercises
  the current code. `RUSTYPAD_NO_PAUSE=1` skips the final pause.
- Isolation: every launched rustypad process gets `RUSTYPAD_CONFIG_DIR`
  pointing to a fresh `%TEMP%\rustypad-recovery-e2e-<guid>` folder (with
  `RUSTYFILES_LOOK` removed); the caller's environment is restored and the
  temp folder removed in `finally`. Real `%APPDATA%`/`%LOCALAPPDATA%` rustypad
  data is never touched. Only a synthetic marker string is typed; document
  text is never printed (results show lengths and booleans only). The script
  stops only the process IDs it started.
- Checks (each printed as PASS/FAIL; exit code 0 and final line
  `E2E_RECOVERY_OK` only if all pass):
  1. continuous typing for ~3.2 s with no 900 ms pause produces a
     `recovery-<pid>-<stamp>.json` snapshot during typing, belonging to the
     running process and with non-empty text;
  2. after a forced termination (`Stop-Process -Force`) the snapshot remains
     and still parses;
  3. relaunch and Enter (Restore) writes a new snapshot for the new process
     with identical text before removing the old source snapshot, leaving no
     `.json.tmp` files;
  4. killing that process immediately after Restore keeps the new snapshot
     readable with the same text;
  5. relaunching again and pressing Enter restores again and leaves exactly
     one snapshot belonging to the current process with the same text.
- Local result (2026-12-27): passed locally against
  `target\release\rustypad.exe` rebuilt with `cargo build --release --locked`
  (8 passed, 0 failed, `E2E_RECOVERY_OK`, no leftover processes or temp
  folders) when started through `cmd /c test-recovery-e2e.bat` (two runs) and
  directly with `powershell.exe -NoProfile -ExecutionPolicy Bypass -File
  scripts\test-recovery-e2e.ps1`. Snapshot change detection uses the .NET
  SHA-256 helper from `scripts\common.ps1` (`Get-Sha256Hex`), not the
  `Get-FileHash` module cmdlet, so the `.bat` path also works under Windows
  PowerShell 5.1 when the caller exported a PowerShell 7 `PSModulePath`; a
  hashing failure is reported as `hashError=...` in the failing check detail
  instead of appearing as `snapshot=none`. Re-run on 2026-12-28 for the 0.1.1
  candidate: passed 8/8 (`E2E_RECOVERY_OK`). It has not run on GitHub Actions or
  another machine. It is timing-sensitive on a heavily loaded desktop: if an
  Enter/Restore check times out, rerun once; it is not part of CI.

## Templates and files

- `docs/addons-entry.template.json` — historical/illustrative placeholder entry
  (contains `<GITHUB_USERNAME>`, `<SHA256...>`, size 0); not submittable. Kept
  only because `addon-check.ps1` requires the file to exist.
- `docs/upstream-addons.patch.template` — historical/illustrative minimal patch
  inserting the template at the end of upstream `addons.json`; it applied to an
  older upstream state and **no longer applies cleanly to current upstream
  `main`**; not submittable.
- Real deliverables are generated by `scripts/prepare-addon-entry.ps1` into
  gitignored `dist\`: `dist\addons-entry.json`, `dist\addons.patch`,
  `dist\addons.json.new` (from the public release; local artifacts, not
  committed). See `docs/ADDON_SUBMISSION.md`.
- `dist/` is ignored by Git and must never be committed or uploaded manually as
  the official package.
