# RustyFiles integration research and contract

## Editor integration (0.1.2 local release candidate; latest public release 0.1.1)

**Status 2026-12-29:** the repository is at version **0.1.2** as a **local
release candidate** (final code HEAD `73584a0`; all commits local, not pushed,
tagged, published or cataloged). The latest public release and catalog listing
remain **0.1.1**. The local package `dist\rustypad-0.1.2-x64.zip` (7,120,196
bytes, SHA-256 `bd59802a...65f10ce`) is local-only. Three independent choices
determine how a file opens:

- **Start and HyperSearch** use shortcuts managed by installed RustyFiles
  builds containing [#7238](https://github.com/gelenmedya/rustyfiles/pull/7238).
  The December 27 nightly `a6a400d` and stable 1.3.5 still limit them to four
  add-ons. A user shortcut to `rustypad\current\rustypad.exe` works on older
  installed copies with the junction. The add-on itself never creates shortcuts.
- **F4 / Edit** belongs to RustyFiles. The [separate host patch](../integration/)
  adds a Windows-only settings page and Tools choice. There is no automatic
  switch on install or update. The host resolves `addon:rustypad` through
  `installed.json`, passes theme, language and look, and opens up to 20 files
  in separate processes with `--` before each path. The choice also works
  without a `current` junction. Remove resets only that selection. The host
  displays launch errors. A missing add-on outside normal removal requires
  selecting Automatic or another editor. **Host patch status:** rebased to
  upstream `main` `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (commit
  `64d4a40`); `git apply --check` clean in a temp clone and rustfmt parse OK;
  the standalone gate logic compiles/runs (0.1.0/0.1.1 skip `uninstall`; 0.1.2
  only exact `--uninstall`; none/other argument error). **Full host crate
  compile/tests were NOT run** — network unavailable / blobless clone
  incomplete. The patch is optional, unmerged and not required for 0.1.2; do
  not gate the release or catalog on it.
- **Windows `.txt`** is an explicit action in the 0.1.2 development editor:
  Settings → .txt files in Windows → Set up. It registers a candidate for this
  user, calls `SHChangeNotify`, and opens
  [Default Apps](https://learn.microsoft.com/windows/apps/develop/launch/launch-default-apps-settings)
  with `ms-settings:defaultapps?registeredAppUser=rustypad`. The user chooses
  `.txt` and confirms the editor. This does not intercept `notepad.exe`, change
  `UserChoice`, or write a RustyFiles setting. No elevation is requested. The
  released 0.1.1 ZIP does not contain this feature (read-only registry access).
- **Look language (0.1.2):** rustypad follows the resolved `language` from
  `look.json` live for all 49 RustyFiles languages (English fallback; the
  launch argument may still say `system`). This needed no upstream change;
  upstream still has no per-add-on language selection.
- **Look following standalone:** standalone Windows launches also follow the
  installed `%LOCALAPPDATA%\rustyfiles-addons\look.json` unless isolated
  (`RUSTYPAD_CONFIG_DIR`/`RUSTYFILES_CONFIG_DIR`); `FollowRustyFiles` stays
  default and explicit local themes persist.

`src/associations.rs` uses a transaction under `HKCU\Software` for
`Classes\rustypad.Text` (owner, command, icon and capabilities),
`Classes\.txt\OpenWithProgids` (named value `rustypad.Text`) and
`RegisteredApplications` (named value `rustypad`). An installed add-on needs
a `current` junction pointing at this copy for setup. Standalone registration
uses the executable's actual path. Remove the listing before moving a standalone
copy. Portable add-on installations without a junction cannot register.
`RUSTYPAD_CONFIG_DIR` or `RUSTYFILES_CONFIG_DIR` isolates the app from system
registration. Setup rejects conflicting values and paths containing `%`.
Cleanup checks ownership, removes only matching values, prunes empty private
keys and tolerates a missing junction. Shared keys remain. Select a different
Windows default first. Only the exact single argument `--uninstall` performs
headless cleanup, before any settings, recovery or UI startup (any other
argument does not run cleanup).

**Catalog rollout prerequisite (owner decision; unresolved).** RustyFiles
reads `uninstall` from the *current* catalog even when an older release is
installed, and **no upstream version gate exists** on `bf12bb79` (verified:
`git log -S'uninstall' e3a96bd..main` is empty). On unpatched hosts
0.1.0/0.1.1 would open a normal window for this unknown flag, potentially
show recovery, and be terminated after up to two minutes. Therefore:
**do not add `"uninstall": "--uninstall"` to the live catalog entry until a
safe rollout is agreed with the maintainer** (an upstream gate, or a
maintainer-approved ordering/announcement). Until then a 0.1.2 catalog entry
without `uninstall` is blocked on maintainer guidance, not decided silently by
agents. The host patch skips legacy versions and retains newer installations
if the cleanup argument is missing or invalid, spawning fails, cleanup fails
or the wait times out. The entry generator requires `-LegacyRemovalReviewed`
to introduce the field for a release newer than 0.1.1; never attach it to the
old releases. `-SkipPackage` with a reused local ZIP omits the field; rebuild
from source for lifecycle testing. Do not distribute this development build
as 0.1.1.

**0.1.2 local integration checks (2026-12-29):**

- `scripts/test-addon.ps1`, `test-addon-lifecycle.ps1`,
  `prepare-addon-entry.ps1` parse with 0 errors in PS 5.1 and 7.7.1.
- `prepare-addon-entry.ps1` offline fixtures PASS in PS 5.1 and 7: new 0.1.2
  plus old 0.1.1 without `uninstall` requires `-LegacyRemovalReviewed`, inserts
  `"uninstall": "--uninstall"` once after `locales`, preserves
  `locales.zh-Hans` and other fields; existing 0.1.2/newer with `uninstall`
  updates without the gate; unexpected `uninstall` and legacy-with-`uninstall`
  negatives are rejected; outputs are byte-identical between PS 5.1 and 7.
- `--uninstall` isolated twice (`RUSTYPAD_CONFIG_DIR` set): exit 0, no
  window/process, config unchanged, real HKCU untouched. Real registry
  uninstall was **not** run (owner safety); association logic is covered by
  unit tests using KTX rollback under a synthetic root. Real `.txt`
  registration/removal and Default Apps flow are not live-verified.
- Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`): **ALL
  PASS, no defects** — final E2E tabs 11/11, recovery 11/11, UI 25/25
  (`E2E_UI_OK`, no flakes); de-DE discard recheck 9/9 + fr-FR spot-check
  PASS; startup/Open error real GUI checks 28/28; earlier 49-language and
  keyboard/a11y QA PASS. Curated owner screenshots (18 PNGs) captured in QA
  evidence and staged for owner review in local `dist\screenshots-0.1.2\`;
  tracked `docs/screenshots/` remain 0.1.1 until approved.
- Startup/Open file errors: startup errors close the launch window on OK,
  Enter, Escape or native close; in-session Open errors keep the current
  document. **Real GUI checks PASS 28/28 on the final 0.1.2 build:** single
  missing path exits cleanly (exit 0) via Enter/Escape/OK click/WM_CLOSE/X
  (EN); multi-path both orders (`missing valid`, `valid missing`, EN) open the
  valid tab clean, show one localized single-error dialog, ignore WM_CLOSE
  while modal, Enter/OK dismiss keeps the doc editable (typed marker, exact
  snapshot, title `*valid.txt`), Don't Save exits 0 original unchanged; RU
  quick pass (localized `Не удалось открыть файл`/`ОК`, WM_CLOSE ignored,
  Escape dismisses, typing works, localized unsaved dialog, exit 0). Honest
  limit: the native File→Open dialog failure is not automated; the in-session
  dialog message path is covered by the multi-path batch error over an open
  document + structured-notice tests, and the message body was verified
  visually (not as a UIA text node).
- Local package/readiness: `package.bat` exit 0 (local ZIP 7,120,196 bytes,
  SHA-256 `bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`,
  local-only);
  `addon-check.bat` exit 0, Stage A PASS, Stages B/C `[----]` locally.
- PR assessment (`.agent/reports/0.1.2-pr-assessment.md`): **no RustyFiles code
  PR is required** for 0.1.2; the host patch is optional; the catalog PR is
  required to list 0.1.2 only after a public release, and the `uninstall`
  question needs maintainer coordination first.

The release audits below refer to their stated revisions.

This document records what the RustyFiles desktop ecosystem actually supports
for add-ons and how rustypad integrates with it, based on upstream source code
rather than assumptions. rustypad is an independent MIT project and does not
claim partnership with or endorsement by the RustyFiles author.

## 1. Upstream revision studied

- **Fresh check for 0.1.2 (2026-12-29 evening, 17:54–17:58Z; source/docs/tags
  verified, Releases API unavailable):** upstream `main` =
  `bf12bb7934bb2a8b9bd3da8c176888793aa9997a` (2026-12-29T17:16:14Z), workspace
  `1.3.6-beta.1`; tags `v1.3.6-beta.1` (`97aa18ae...`, release publication
  unverified) and stable `v1.3.5` (`f64254b4...`); `docs/addons.md` (10,891 B),
  `docs/addons/look.md` (6,290 B, 83 lines) and `docs/addons/catalogue.md`
  (6,473 B, 81 lines) are byte-identical to the earlier `34496a8` check;
  `addons.json` 145,025 B, SHA-256 `3d2464fd...69361e3d`, 34 entries,
  `rustypad` index 23 unchanged v0.1.1 with `locales.zh-Hans`, no `uninstall`;
  `rf-i18n` relative-time wording only (49-language set unchanged);
  `addon_look.rs` unchanged (`language` = resolved code, never `system`);
  `AddonInfo` fields unchanged; `addons_page.rs` `start_program_with` takes
  `extra: Vec<impl Into<OsString>>` and still passes `--theme --lang` +
  `RUSTYFILES_LOOK`; no generic settings/editor API; no upstream old-host
  uninstall gate. Local host patch was rebased to `bf12bb79` (commit `64d4a40`,
  apply check + rustfmt OK, full host compile/tests not run). Details in
  `docs/UPSTREAM_TRACKING.md` and `.agent/reports/0.1.2-pr-assessment.md`.
- Repository: <https://github.com/gelenmedya/rustyfiles>
- Branch `main`, commit **`d8a815dac73a374ae00fd76a747cae0e1d870ca8`**
  (2026-12-27 04:08:44 +03:00, "The first letter of a menu row's name marks it
  when no row has that key"), shallow clone studied for this adaptation.
- Later fresh checks (2026-12-27): `main` reached
  `9a1166957b35c23dea776cad9b525fff773bba34` (29 commits ahead), then
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (21 more commits, 50 ahead of the
  audited baseline), then `fc08c41c8be38840b4b6d126bbd736be5b518769`
  (2026-12-27T15:08:20Z; 577 commits ahead of `11c2033`, 627 ahead of the
  pinned `d8a815d`). At `fc08c41`: `docs/addons.md` changed once since
  `c870ec2b` — commit `52ab3c6c` (2026-12-27T05:35:46Z) adds the optional
  `locales` map (localized `summary`/`description`/`usage`, missing fields fall
  back to English); rules 1–7 and entry requirements unchanged; `addons.json`
  at `fc08c41` had 21 entries, last `obriva`; `crates/rf-glass/src/engine.rs`
  changed +63/-7 (commits `b9a34a3d`, `4f77a19a`, `ff20b630`: Windows 10/Dock
  glass internals, no public API change); `rf-gpui` pin unchanged. The
  `look.json` v1 contract, catalog schema and install/remove/update contract
  were unchanged; no mandatory adaptation for rustypad 0.1.0.
- Catalog verification follow-up (same day): upstream `main` advanced to
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and then
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c`. Upstream `addons.json` was
  unchanged between those two commits (87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`,
  23 entries, last `rusty-rdc`; new since `fc08c41`: `mrpicker`, `rusty-rdc`).
  The 10 non-catalog files changed at `c34d2e7c` were in `rf-app`
  (archive_view/folder_view/image_cache/preview), `rf-linux` (devices/platform),
  `rf-ui` (input/layout & size) and `rf-win` (winkey fakes/service); they were
  not audited in detail and no full docs/upstream re-audit was repeated after
  `fc08c41`. See `docs/UPSTREAM_TRACKING.md` for the verified tracking record.
- **Fresh check after acceptance (2026-12-27 21:25–21:33 UTC):** upstream `main`
  is `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (2026-12-27T21:26:12Z; 187
  commits ahead of `fc08c41`). `docs/addons.md` is unchanged since
  `52ab3c6c` (confirms the VirusTotal requirement at lines 36–38, update =
  newer version + new files at ~line 155, PR title style example at ~line 166:
  "MyAddon in the add-on list is 0.2.0"). `addons.json` has **25 entries**:
  `rustypad` 24th (0.1.0, community, `experimental: true`), last `dockplay`
  (PR #6876). PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) ("Add rustypad to
  the add-on catalog") was merged by `gelenmedya` on 2026-12-27T21:05:44Z
  (merge commit `c4f5c9542496a844658bcefc757f35142ab2d3de`; head `f7e915ac`;
  only `addons.json`, +27/-0). Maintainer commit `471d0a4c` reformatted only
  whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of the
  entry equals the generated entry (key order identical). Contract paths are
  unchanged since `fc08c41` (`addons_page.rs` only has a 3-line hypersnip
  settings-search fix); no dialog env var or API was added. Releases unchanged
  (`v1.3.4` stable, `v1.3.5-beta.2` prerelease); `rf-gpui` pin unchanged.
  Installed main RustyFiles was observed as `1.3.5-nightly.20261227.ga6a400d`.
- **Fresh check for the 0.1.1 work (2026-12-27 21:48–21:51 UTC,
  upstream-guardian):** `main` was still
  `b7be8850e69ed6e1def58d20178dfd16e7b3a38d` (zero commits since the
  21:25–21:33 UTC check); `docs/addons.md` unchanged since `52ab3c6c`;
  releases unchanged (`v1.3.4` stable, `v1.3.5-beta.2` prerelease); no add-on
  contract or dialog API changes; no mandatory adaptation. The picker hook
  behavior was re-confirmed in source (`crates/rf-dialog`, `dialog_reg.rs`,
  `picker.rs`).
- **Fresh audit for rustypad v0.1.1 (2026-12-28, upstream-guardian; full
  details in ignored `.agent/reports/upstream-audit-0.1.1.md`):** upstream
  `main` = **`fc23e84318373ce685a0fcde589f24454ef63ece`** (2026-12-27T22:10:11Z,
  "rustyfiles 1.3.5-beta.3"). 15 commits since `b7be8850` with **zero net `.rs`
  changes** (translations in 47 languages, macOS Cyberduck drop fix, version
  bump, merge). Latest stable `v1.3.4` (2026-12-24T18:21:28Z); latest
  prerelease `v1.3.5-beta.3` (id 500077607, published 2026-12-27T22:32:57Z);
  workspace version `1.3.5-beta.3`; `rf-gpui` pin `99997d0a…` unchanged;
  `rf-glass` source unchanged. `docs/addons.md` unchanged since `52ab3c6c`
  (169 lines, SHA-256 `6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`);
  `addons.json` byte-identical to baseline (91,383 bytes, SHA-256
  `8B12196161B279E9A8B32EF2B3DF460C39366C87744B5CA5CAE0B193E944C660`, 25
  entries, rustypad 24th index 23, last `dockplay`). **No add-on contract or
  `look.json` change; no mandatory adaptation for 0.1.1.** The audit also
  confirmed the add-on settings/editor limitations in §3.2 and the picker/env
  facts in §3.1.
- Workspace version in `Cargo.toml`: `1.3.5-beta.3` (was `1.3.5-beta.2`);
  license MIT, Copyright (c) 2026 Özer Güzel (gelenmedya).
- Primary upstream references at that commit:
  - Authoring contract: `docs/addons.md`
  - Catalog: `addons.json`
  - Look writer: `crates/rf-app/src/addon_look.rs`
  - Add-on store/launcher: `crates/rf-app/src/addons_page.rs`
  - Install/update/remove/download: `crates/rf-app/src/addons.rs`
  - Folder process lookup/termination: `crates/rf-win/src/folder_procs.rs`
  - Settings/backdrop/looks: `crates/rf-app/src/settings.rs`,
    `crates/rf-app/src/theme.rs`, `crates/rf-app/src/themes.rs`
  - HyperGlass engine: `crates/rf-glass/src/lib.rs` (crate `rf-glass`)
- Compatible add-ons and fork studied (shallow clones):
  - HyperTask `66d7b9a` (`src/glass.rs`, `src/app.rs`, `Cargo.toml`): uses
    `rf-glass` via git rev, keeps Mica while Starting, transparent on Running,
    frozen-while-behind setting, HyperGlass sliders.
  - RustyWallpaper `1ae569a` (`src/look_file.rs`, `src/glass.rs`): full
    `look.json` reader, `resolve_path`, `legacy_look`, `rf_glass::set_look`,
    `set_flat_maximized(true)`, `set_freezable`.
  - RustyGroups `1ad54fa` (`src/look.rs`): `look.json` polling with
    `(modified, len)` stamp, material names, `#RRGGBB`/`#RRGGBBAA`, wash formula.
  - RustyNotes `73d54b1` (`Cargo.toml`, `src/look.rs`): `rf-glass` git rev plus
    `gpui`/`gpui_platform` from `gelenmedya/rf-gpui`.
  - `gelenmedya/rf-gpui` `99997d0` (`FORK.md`): documents the required GPUI
    change "A window's content is its topmost composition target" and Acrylic
    as `DWMSBT_TRANSIENTWINDOW`.
- The installed test copy on this machine reports version
  `1.3.5-nightly.20261225.g71619f2`; it was used only in an isolated copy with
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_ADDONS_MANIFEST` and
  `RUSTYFILES_MULTI_INSTANCE=1`.

## 2. Add-on package and lifecycle

- Add-ons are **separate executables**, never code loaded into RustyFiles.
- Package: one ZIP per architecture; `<id>.exe` at the top of the ZIP; other
  needed files beside it at the root. rustypad ships `rustypad.exe`, `README.md`,
  `LICENSE`, `THIRD_PARTY_NOTICES.md` at the root. No source, debug files,
  `target/`, logs, or settings are included.
- Install roots:
  - Installed RustyFiles: `%LOCALAPPDATA%\rustyfiles-addons\<id>\<version>\`
    with `<id>\installed.json` = `{"version":"0.1.0","exe":"rustypad.exe"}` and
    a `current` junction for installed copies.
  - Portable or `RUSTYFILES_CONFIG_DIR` copy: `<config dir>\addons\<id>\<version>\`.
- Updates: new version is downloaded, SHA-256 checked against the catalog
  manifest, unpacked in a staging folder, `installed.json` switched, and older
  version folders removed on a best-effort basis if not locked by a running
  process (`addons.rs:926-998`, `addons_page.rs:572-618` at `11c2033`; contract
  unchanged at `fc08c41`). The Update path does **not** stop or kill a running
  old generic add-on process (`install_blocking` only special-cases
  `hyperdrive`/`hyperdownload`/`hypersnip`; e.g. an open rustypad 0.1.0 window
  keeps its old folder until closed). rustypad's settings and recovery live
  outside the add-on folder, so updates preserve them.
- Remove: RustyFiles optionally runs the catalog `uninstall` argument (up to
  120 s; only when the field starts with `--`), waits up to ~3 s polling
  `running_in` for processes running from the add-on folder (no close request
  or `WM_CLOSE` is sent; `addons_page.rs:786-858` at `11c2033`), then
  `folder_procs::end_in` calls `TerminateProcess(handle, 1)`
  (`folder_procs.rs:43-61`), and `addons::remove` deletes the add-on folder
  only. It does not delete data elsewhere. Released 0.1.1 changes nothing outside its
  own settings/recovery, so **no `uninstall` argument is needed**; because
  Remove force-terminates a running rustypad with unsaved text, the recovery
  snapshot in `%LOCALAPPDATA%\rustypad\recovery` (or the isolated config's
  `recovery` folder) survives and is offered on the next start of rustypad.
  The public HTTPS Remove run observed: the window was gone in ~5 s and the UI
  returned to `Install`; two runtime-locked files (`rustypad.exe`,
  `THIRD_PARTY_NOTICES.md`) remained in the add-on folder on disk right after
  Remove because the process was still exiting — an upstream timing nuance,
  not a data-safety issue (no user documents involved).
- Other changes at `fc08c41` since `11c2033`: optional `locales` support in
  `addons.rs`/`addons_page.rs` (rustypad entry does not use it),
  `remove_start_entries()` cleanup when RustyFiles itself is uninstalled (not
  rustypad's uninstall), off-UI-thread install/extension/browser-check caching,
  card state and locale display. Launch contract unchanged: Open starts
  `<id>.exe --theme <system|light|dark|black> --lang <code>` and sets
  `RUSTYFILES_LOOK` to the full path of `<add-ons folder>\look.json`; Open
  passes no file path.
- Launch contract: Open starts `<id>.exe --theme <system|light|dark|black>
  --lang <code>` and sets `RUSTYFILES_LOOK` to the full path of
  `<add-ons folder>\look.json`. Unknown extra arguments must be accepted
  quietly. Open passes no file path.
- **Listing and next updates:** rustypad 0.1.0 was listed in upstream
  `addons.json` as a community add-on marked `experimental` (like every new
  community add-on; PR #7018 merged 2026-12-27T21:05:44Z). For 0.1.1 the
  existing `rustypad` entry was updated in place (new `version`, release URL,
  SHA-256 and size — never append a duplicate), and the PR included a new
  VirusTotal scan link for the new ZIP, with PR title
  `rustypad in the add-on list is 0.1.1` (style per `docs/addons.md`).
  `scripts/prepare-addon-entry.ps1` was rewritten to replace the single
  existing entry in place (preserving unrelated entries/fields/formatting,
  emitting `dist\addons-entry.json`, `dist\addons.json.new`,
  `dist\addons.patch`, verifying patch apply byte equality; earlier offline
  mock test 93 PASS/0 FAIL across 7 scenarios on PS 5.1 and 7.7.1). The first
  real run against the public `v0.1.1` release exposed a verification-dir bug
  (`git apply` inside the project worktree silently skipped the patch); the
  script was fixed (`+26/-4`: `git init` verify temp dir, non-zero fails,
  rejects `Skipped patch`; no offline harness in repo) and the live run then
  exited 0: `dist\addons-entry.json` 2,498 B (SHA-256 `A41A8FBE...50F3AB`),
  `dist\addons.json.new` / identical `dist\addons.json` 91,383 B (SHA-256
  `A8D7EE08...3A054`; 25 entries, `rustypad` index 23, only entry 23 differs),
  `dist\addons.patch` 3,457 B (SHA-256 `6EDC110D...894F47D`, 42 lines, two
  hunks; `-c core.autocrlf=false` reproduces `addons.json.new`), updated entry
  version `0.1.1` with release URL/SHA-256/size `6575782` and `v0.1.1` icon/
  screenshots. Upstream catalog tests with the updated entry passed (13/13
  `addons_page`, 1/1 `who_made_an_addon` at `fc23e843`); the owner-supplied
  VirusTotal link matches the published ZIP
  <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>.
  The catalog now lists **0.1.1** (experimental): catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) (title
  `rustypad in the add-on list is 0.1.1`, head `5627d0a`, base `fc23e843`, only
  `addons.json` +9/-9) was **merged** by maintainer `gelenmedya` on
  2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; 0 review comments, 0 review
  submissions, 1 issue comment; maintainer comment 2026-12-28T15:09:04Z
  confirmed reading the changes since 0.1.0 and that the ZIP matches its hash).
  Its pre-merge PR CI run `52219521222` overall failure was only the
  pre-existing upstream `deny` job (build/test jobs passed; unrelated PR #7112
  same pattern; exact cargo-deny log requires GitHub sign-in). Fresh upstream
  check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
  add-on list"); `addons.json` 107,547 bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` still index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut rule
  (no impact on rustypad); releases API rate-limited (403), latest stable/
  prerelease not re-queried on 2026-12-29.

## 3. Launch and file-open paths

- **From the add-on card (Open):** rustypad receives `--theme`, `--lang`, and
  `RUSTYFILES_LOOK`; it starts with an empty document and follows the look.
- **Standalone:** no arguments/env → rustypad checks `<add-ons folder>\look.json`
  two folders above its program folder; if absent, uses Windows system theme and
  Solid material. Document paths can be passed as one positional argument or
  `--open <path>`; `--` ends flag parsing.
- **File types rule in RustyFiles:** Settings → File types ("Programs by file
  type") stores absolute program paths per extension (`OpenRule`, raw paths)
  and starts the chosen program with the quoted file path as one argument
  (`openrules::file_argument`) without `--theme`/`--lang`/`RUSTYFILES_LOOK`.
  rustypad accepts that path. Because RustyFiles stores a versioned path
  (`...\rustypad\<version>\rustypad.exe`), an add-on update changes it; there is
  no stable "current launcher" contract for rules at the audited revision.
  RustyFiles had no generic add-on API to pass the currently selected file when
  an add-on is opened from the store; this is an upstream limitation, not a
  catalog blocker per `docs/addons.md`. RustyFiles never changes Windows file
  associations itself.
- No context-menu integration is invented; released 0.1.1 does not modify registry
  associations, Windows "Open with", or RustyFiles settings.

### 3.1 RustyFiles' own Open/Save picker and rustypad file dialogs (research 2026-12-27/28)

Owner-reported gap: Ctrl+O / Ctrl+Shift+S in rustypad 0.1.0 show the standard
Windows Explorer-style dialog, not the RustyFiles picker (a RustyFiles window
with tabs, file list, preview, "File name" box, filter and Select/Cancel).

Upstream facts verified in source:

- That UI is RustyFiles' own "Open / Save dialog of other apps" in
  `crates/rf-app/src/picker.rs`: a normal RustyFiles Workspace window with tabs,
  file list, preview and a bottom file-name box, filter and
  Select/Save/Cancel buttons.
- Mechanism: `crates/rf-dialog` builds `rustyfiles_dialog.dll`, registered
  per-user (HKCU) as a COM server for `FileOpenDialog`
  `{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}` and `FileSaveDialog`
  `{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}` (`crates/rf-win/src/dialog_reg.rs`,
  `crates/rf-dialog/src/lib.rs`, `ipc.rs`, `proto.rs`). The DLL implements
  `IFileOpenDialog`/`IFileSaveDialog` wrappers and on `Show()` sends JSON over a
  named pipe to `rustyfiles.exe --pick <pipe>`. The setting "rustyfiles in Open
  / Save dialogs" is on by default for fresh installs (`set_file_dialogs`).
  Bypasses exist for some built-in apps, a user list, the environment variable
  `RUSTYFILES_WINDOWS_DIALOG=1`, and 32-bit/elevated apps. A stable copy lives
  under `%LOCALAPPDATA%\rustyfiles-dialog\` with a `rustyfiles-exe.txt`
  sidecar.
- **This is not a documented add-on API.** `docs/addons.md` has no dialog/IPC
  contract; add-ons get only `--theme`, `--lang` and `RUSTYFILES_LOOK`. It
  works automatically, however, for any app that uses the modern COM common
  dialogs `IFileOpenDialog`/`IFileSaveDialog` (for example through the `windows`
  crate or GPUI's `cx.prompt_for_paths`/`prompt_for_new_path`;
  `gpui_platform_windows` 0.3.0 uses those COM classes).
- rustypad 0.1.0 (`src/file_dialog.rs`) used the legacy
  `GetOpenFileNameW`/`GetSaveFileNameW` (`comdlg32`, `windows` crate
  `Win32::UI::Controls::Dialogs`), which the hook does **not** intercept — hence
  the standard Windows dialog in 0.1.0. Other community add-ons that use GPUI
  `prompt_for_paths`/`prompt_for_new_path` get the RustyFiles picker (RustyNotes
  `nilcasane/rustynotes`, whose README notes it; Quick Share
  `ilryz/rfquickshare` uses `cx.prompt_for_paths`). RustyNotes clears
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` in its own process so the spawned picker reaches
  the normal RustyFiles session — relevant for isolated test stands.
- Open upstream PRs #7013 "Open and Save windows go along…" (and #6991/#7010)
  are **not merged**; they are about steering the standard Windows dialog's
  folder, not replacing it, and are not an add-on API.

**Implemented and released in 0.1.1 (tag `v0.1.1` = `2f5f727` on `main`,
2026-12-28; base commit `50229b4` + 0.1.1 review/release commits):**
`src/file_dialog.rs` uses COM
`IFileOpenDialog`/`IFileSaveDialog` on a dedicated STA thread with the rustypad
owner HWND, localized title/filters, initial folder/name, overwrite prompt and
single-file selection. `pick_open_file`/`pick_save_file` return
`Result<Option<PathBuf>, FileDialogError>`: Cancel is `Ok(None)`; COM
initialization, thread start, `CoCreateInstance`, configuration, non-cancel
`Show`, `GetResult` or `GetDisplayName` failures return `FileDialogError`, and
the app shows a localized modal error (`FileDialogErrorTitle`/
`FileDialogErrorMessage` EN/RU) instead of doing nothing; a `ComGuard`
balances `CoUninitialize`; non-Windows returns `Ok(None)`. `Cargo.toml` adds
`Win32_UI_Shell_Common`, `Win32_Storage_FileSystem`, `Win32_Security` and
`Win32_Security_Authorization` and removes `Win32_UI_Controls_Dialogs`; no new
dependencies (`windows` stays 0.62.2, third-party `Cargo.lock` pins unchanged).
The picker appears when the user's RustyFiles integration is enabled; the
modern Windows dialog otherwise. This integration is still **not a documented
add-on API**.

**Environment decision (changed during 0.1.1 review):** an early draft adopted
RustyNotes' clearing of inherited `RUSTYFILES_CONFIG_DIR`,
`RUSTYFILES_INSTANCE` and `RUSTYFILES_MULTI_INSTANCE` at startup
(`use_default_picker_session`). Source review showed that RustyFiles does
**not** set those isolation variables for child add-ons on a normal launch;
the clearing was a no-op in normal use and it **broke legitimate
environment-isolated instances** by making the picker escape to the default
profile. The clearing was removed. rustypad now **does not modify its
environment**: the picker hook and `--pick` inherit it unchanged, so the picker
stays in the launching instance/config group. `RUSTYFILES_LOOK` is read
normally and untouched. Hook bypasses: `RUSTYFILES_WINDOWS_DIALOG=1` (truthy)
and `RUSTYFILES_DIALOG_OFF=1` (any value) force the standard Windows dialog; the
source-verified hook DLL also falls back to the real Windows dialog if the
`--pick` helper fails or times out. In an isolated config with no running
instance in that group, `--pick` starts a picker-only RustyFiles process using
that isolated config (documented and verified live).

Live verification (2026-12-28, isolated `RUSTYPAD_CONFIG_DIR`, evidence in
ignored `.agent/reports/live-dialog-*` and `.agent/*.ps1`):
- Hook ON, normal running RustyFiles: Open EN/RU and Save As EN open the
  RustyFiles picker in the running session; owner window disabled while modal,
  foreground is the picker, Escape closes it, owner re-enabled, app alive.
- Hook OFF: `RUSTYFILES_WINDOWS_DIALOG=1` Open EN/RU + Save As EN and
  `RUSTYFILES_DIALOG_OFF=1` Open show the standard modern Windows `#32770`
  dialog in rustypad; modal/Escape/re-enable pass.
- Save As through the picker: new `copy.txt` created with typed content, original
  unchanged; overwrite of an existing file requires the confirm prompt (second
  Enter) and then saves.
- Open existing file through the picker: clicked the second file row + Select →
  title changed to `second.txt - rustypad`, dialog closed, owner enabled.
- Cancel + focus restoration: Save As picker Cancel keeps `Untitled`, owner
  enabled/foreground; typing `a` without reactivation produced `*Untitled` and a
  recovery snapshot with text `a`.
- Unicode + spaces: folder `папка с пробелами и ёлкой`, files `первый файл.txt` /
  `второй файл.txt`; Open picker in the Unicode folder, selected the second
  row; typed `x`; Save As to `новый файл с пробелами.txt` created with `xtwo`,
  original unchanged.
- Recovery during an open dialog: typed text, opened Save As picker, snapshot
  created while dialog open (matching text, version 1); Escape kept owner
  focus; snapshot persisted; after kill + relaunch it was offered and Enter
  restore preserved the text in a new-pid snapshot.
- Isolated environment (`RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE` set): the picker opened as a **new picker-only
  RustyFiles process** (not the owner's running session); config files were
  created only in the isolated temp config; normal sessions untouched; selected
  `second.txt` opened. This proves the environment is no longer cleared and also
  exercises the picker-only/no-running-instance-in-group path.
- Not live-simulated: RustyFiles hook available but its helper unavailable — the
  source-verified DLL falls back to the real Windows dialog; simulating it live
  would require altering the global hook/sidecar, so hook-off live variants
  stand in. The dialog-error modal path is covered by unit tests/code
  inspection, not by an injected COM failure. The standard Windows dialog's
  Unicode/spaces path was not separately automated (picker Unicode/spaces and
  CLI/save tests cover Unicode). The earlier note claiming `IFileDialog` was
  blocked was a test-harness artifact.

### 3.2 Add-on settings and text-editor integration (audit 2026-12-28, source `fc23e843`)

The desired UX "RustyFiles → Add-ons → rustypad → Settings → Use rustypad as
the default text editor" is **not implemented in 0.1.1**. Findings:

- **No generic add-on settings/actions/editor registration exists in the public
  add-on contract.** `AddonInfo` (`crates/rf-app/src/addons.rs:28-78`) has only
  `id`, `name`, `version`, `license`, `source`, `files`, `extension`,
  `experimental`, `by`, `author`, `icon`, `summary`, `description`, `usage`,
  `locales`, `screenshots`, `uninstall` — no settings/actions/editor/hook
  fields. Settings pages/buttons are hardcoded for five first-party add-ons
  (`hyperdownload`, `hypertask`, `inalterm`, `hypersnip`, `hyperdrive`) in
  `addons_page.rs` (`PAGES`/`has_settings`/`addon_settings`), `settings_nav.rs`,
  `settings_spec.rs` and `settings_view.rs`. `has_settings("rustypad")` is
  false. Community add-ons get generic row actions only (Install/Update/Open/
  Check/Remove etc.). Quick Share's separate `integration/*.patch` (settings
  page/context) requires upstream changes and is not upstream; inalterm PR #2969
  (merged 2026-12-15) is a first-party hardcoded precedent.
- **Existing editor configuration:** `Settings.text_editor_path`
  (`crates/rf-settings/src/lib.rs:2275-2277`, default empty) in
  `%APPDATA%\rustyfiles\settings.toml` (or `RUSTYFILES_CONFIG_DIR` / portable
  data dir). UI: **Settings → System → Tools → Text editor (F4)** with choices
  + Browse (`*.exe;*.cmd;*.bat`) + Automatic; empty means `notepad.exe`.
  `EditFiles` (F4/toolbar/command palette) calls
  `workspace::edit_in_text_editor(paths, text_editor_path)`: `notepad.exe`
  starts one process per file (max 20); any other program gets **all selected
  paths in one process**, cwd = first file's folder, **no**
  `--theme`/`--lang`/`RUSTYFILES_LOOK`. Current `e3a96bd` reports launch
  failures with a notice. Also used by "Edit settings file". File-types rules
  (`OpenRule`, raw paths) are separate; RustyFiles never changes Windows
  associations. rustypad accepts only one path and ignores extra positional
  arguments, so multi-select F4 opens only the first file. Settings history
  can contain earlier choices; only the active setting determines F4.
- **Manual workaround (partial, user action required):** in RustyFiles choose
  Settings → System → Tools → Text editor (F4) → Browse and select
  `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe` for
  installed RustyFiles copies. The `current` junction is created only for
  installed copies, not portable/`RUSTYFILES_CONFIG_DIR` copies, and a
  versioned path breaks after updates. Optional File-types rule for `.txt` also
  stores a raw path. No theme/lang arguments are passed, but rustypad's
  standalone look lookup (`..\..\look.json`) works in the standard add-on
  layout. rustypad never changes `text_editor_path`.
- **Host changes proposed (see the separate patch above):** a
  hardcoded rustypad settings page/toggle modeled on inalterm PR #2969 or a
  generic manifest capability (e.g. `roles: ["text-editor"]`), plus
  add-on-aware `edit_in_text_editor` (stable resolution via
  `addons::program("rustypad")`, per-file launch for single-document rustypad,
  theme/lang/look values), cleanup on Remove, and optionally add-on tokens in
  `open_rules`. Relevant upstream files/functions:
  `addons_page.rs::{PAGES,has_settings,addon_settings,remove}`,
  `settings_nav.rs::{Sub,SUBS,arg_of,NEW_SUBS}`,
  `settings_spec.rs::{Page,Page::ALL,addresses}`,
  `settings_view.rs::{SOURCES,text_editor_card,dev}`,
  `rf-settings/src/lib.rs::Settings::text_editor_path`,
  `workspace.rs::edit_in_text_editor`, `actions.rs::EditFiles`,
  `rf-core/src/openrules.rs::OpenRule`, `rf-win/src/openrules.rs::open_in`,
  `addons.rs::{program,steady_program,keeps_own_folder,point_current}`. Keep any
  upstream proposal separate from rustypad releases; do not implement an
  unofficial hack.

## 4. `look.json` contract implemented

Path resolution: `RUSTYFILES_LOOK` if set/non-empty, else two folders above the
program folder (`<add-ons folder>\look.json`). The file is written whole and
atomically replaced by RustyFiles, so rustypad uses a byte-comparing polling
watcher (500 ms) rather than holding a handle.

Schema version 1 fields read by rustypad:

| Field | Type / values | rustypad behaviour |
| --- | --- | --- |
| `version` | integer; layout version | Only 1 accepted; missing treated as 1; other versions ignored (keep last good) |
| `theme` | `light`, `dark`, `black` | Concrete theme on screen; unknown ignored |
| `theme_setting` | `system`, `light`, `dark`, `black` | Fallback when `theme` is absent; `system` resolves against Windows |
| `language` | language code (`en`, `tr`, `de`, `ru`, …) | Supported `en`/`ru` selected, others fall back to English |
| `accent` | `#RRGGBB` or `#RRGGBBAA` | Overrides palette accent |
| `font` | family string | Requested UI family if installed; fallback Segoe UI Variable Text / Segoe UI / system; editor keeps mono |
| `text_percent` | 75..125 (RustyFiles offers 87, 93, 100, 112, 125) | Scales UI and editor text and related dimensions; sanitized to 75..125 |
| `material` | `mica`, `mica_alt`, `acrylic`, `solid`, `glass` | Real DWM material / HyperGlass; rules below |
| `glass` | object with `frost`, `tint`, `refraction`, `saturation`, `surface` 0..100, or `null` | Applied only with `material: "glass"`; each value clamped 0..100 with per-field defaults |
| `colors` | 16 semantic hex colours: `window`, `sidebar`, `content`, `card`, `text`, `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`, `accent_text`, `hover`, `pressed`, `selection`, `danger` | Each valid entry overrides the theme default; `#RRGGBBAA` alpha kept over materials and composited over opaque ground for Solid/Black |

Unknown fields are ignored; invalid individual optional values are ignored;
malformed JSON, empty files, missing files and future versions never crash and
keep the last valid applied look. When the resolved appearance is unchanged no
repaint or material work occurs.

### Material rules

- **Black** theme: always opaque pure black, Solid, no glass/material.
- **Mica (2), Mica Alt (4), Acrylic (3)**: Windows 11 22H2+ (build 22621 or
  later; unknown build 0 treated as capable and verified by DWM call). Below
  that, Safe fallback Solid. DWM `DWMWA_USE_IMMERSIVE_DARK_MODE` follows the
  resolved theme so light Mica/Acrylic use the light tint.
- **HyperGlass (`glass`)**: `rf-glass` crate from RustyFiles pinned at rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`. While starting, Mica is kept
  (Solid where Mica unavailable). When `Running`, DWM backdrop is cleared and
  GPUI background becomes `Transparent`; palette applies RustyFiles'
  `glass_washes(dark, surface)` to window/content backgrounds. On attach
  failure or later `Failed`, glass is detached and Acrylic is applied (Solid
  where Acrylic unavailable).
- `rf_glass::set_look` receives `frost`, `tint`, `refraction`, `saturation`;
  `surface` controls the app's own wash strength (0..100); `set_flat_maximized(true)`;
  `set_freezable(hwnd, true)`; `set_freeze_when_behind(false)`.
- GPUI compatibility: `vendor/gpui_renderer_d3d11` is official 0.3.0 with
  `CreateTargetForHwnd(hwnd, true)` instead of `false`, matching `rf-gpui`.
  Without it rf-glass fails with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`.

## 5. Appearance priority

1. Explicit local override in `%APPDATA%\rustypad\settings.json`
   (`appearance: "local"`, selected local `theme`); replaces theme palette and
   material with Solid; typography and language still follow `look.json`.
2. RustyFiles `look.json` when present and valid ("Follow RustyFiles" default).
3. Command-line `--theme` / `--lang` when no usable look file applies.
4. Windows system light/dark, accent and UI language.
5. Built-in safe defaults matching RustyFiles palettes.

Old 0.1.0 settings containing only `theme` do not switch appearance to Local;
"Follow RustyFiles" remains the default and can always be reselected from
Settings menu after a local override. rustypad never writes `look.json`.

## 6. Settings, data and security audit

- Settings: `%APPDATA%\rustypad\settings.json` (`appearance`, `theme`,
  `word_wrap`); legacy `%APPDATA%\RustyPad\settings.json` read fallback only.
- Recovery: `%LOCALAPPDATA%\rustypad\recovery\recovery-<pid>-<stamp>.json`
  (contains unsaved document text only while modified; snapshot v1 fields
  `version`, `pid`, `stamp`, `saved_at_ms`, `original_path`, `encoding`,
  `line_ending`, `text`). Atomic temp+rename writes; 900 ms trailing debounce
  plus a 2 s max-interval watchdog while typing; synchronous `sync_all` flush
  before every unsaved prompt; restore handoff writes+flushes the restored
  document's new snapshot before checked-removal of the offered source; only
  exact-identity record(s) are ever removed (never folder-wide deletion), so
  multiple processes share the folder safely; startup salvages/cleans complete
  dead-owner canonical `.json.tmp` files only; corrupt/future/mismatched/
  non-canonical/unrelated files are preserved. Cleared on save/clean close.
  `RUSTYPAD_CONFIG_DIR` redirects both settings and recovery for tests.
- Filesystem operations: reads the opened document, settings, look.json,
  recovery snapshots, Windows accent registry value (read-only), writes settings,
  recovery snapshots, atomic save temp file + target update (rename for new
  files; `ReplaceFileW` for an existing Windows target; symbolic links and
  junctions are resolved first and the link target is updated). Nothing is
  written inside the add-on folder; no files outside these locations are
  modified.
- Registry in released 0.1.1: read-only DWM accent and Windows build number (`HKLM` CurrentVersion),
  and read-only UI language API. No registry writes, no autostart entries, no
  scheduled tasks, no services, no file associations, no admin requests.
- Network: **none** in rustypad (no HTTP client dependency, no updater, no
  telemetry). RustyFiles itself handles catalog/download/updates.
- Other processes in released 0.1.1: none started/modified by rustypad (native COM file dialogs
  run in-process on an STA thread; `rf-glass` attaches to its own window only;
  the optional RustyFiles picker is opened by RustyFiles' own per-user COM hook,
  not by a rustypad process). rustypad **does not modify its environment**:
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE`
  and `RUSTYFILES_LOOK` are inherited unchanged, so the picker stays in the
  launching instance/config group (the earlier clearing attempt was removed;
  see §3.1).
- Uninstall argument in released 0.1.1: not needed because that version changes
  nothing outside its own settings/recovery; `docs/addons.md` only asks for
  `uninstall` when something outside its own folder/settings is changed.

### Save safety (maintainer request; implemented and released in 0.1.1, 2026-12-28)

- Historical 0.1.0 behavior: `write_text_file` wrote a sibling temp file
  (`create_new`, `write_all`, `sync_all`) and called
  `fs::rename(&temp_path, path)`. On Windows that replaced a symbolic link
  itself (the target kept its old content) and lost hand-set permissions, NTFS
  ACLs/DACL, hidden attribute, ADS and creation time; external-change/read-only
  checks used `symlink_metadata` (the link, not its target), while reading
  followed links.
- Maintainer request (PR #7018): resolve the link first and use `ReplaceFileW`
  for an existing file, with regression tests. Implemented and released in
  0.1.1 (tag `v0.1.1` = `2f5f727` on `main`: base commit `50229b4` plus 0.1.1
  review/release commits): `resolve_target`
  canonicalizes the parent folder (following intermediate links/junctions),
  then follows the leaf symlink chain via `read_link`/`symlink_metadata` up to
  64 hops (absolute and relative targets; root-relative handled by
  `Path::join`), updating the resolved target in place and never
  replacing/deleting the link. `resolve_target` captures `logical_path` in the
  same resolution pass, so `DiskFingerprint.resolved_target` and
  `logical_target` both come from one resolution (at load one `resolve_target`
  call; after save from the final `second` `ResolvedTarget`), with no
  independent second parent resolution. Existing Windows targets are replaced
  with `ReplaceFileW(resolved, temp, null, 0, null, null)` (temp closed first
  and created in the target folder; flags 0 — no `REPLACEFILE_WRITE_THROUGH`,
  no `IGNORE_*`). New/absent targets and non-Windows still use the sibling
  temp + rename. `Win32_Storage_FileSystem` is an explicit feature (also
  `Win32_UI_Shell_Common`, `Win32_Security`, `Win32_Security_Authorization`
  for the dialog/DACL test; `windows` 0.62.2 unchanged, third-party
  `Cargo.lock` pins unchanged, no new crates; root version 0.1.1).
- Preserved: creation time, DACL, alternate data streams, hidden and system
  attributes — asserted by the single local Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`, which checks
  hidden and system attributes in addition to DACL (SDDL via `icacls`/
  `GetNamedSecurityInfoW`/`ConvertSecurityDescriptorToStringSecurityDescriptorW`),
  ADS and creation time; there is no separate attribute test. Hard links are
  broken by `ReplaceFileW` (other hard-link aliases keep old content; tested
  and documented). EFS/encryption/compression/owner/SACL preservation is
  **not** claimed or verified; EFS detection is still not implemented.
- Policy and errors: `DiskFingerprint` gained `resolved_target` and
  `logical_target`; a retargeted link (even with identical
  content/length/mtime) is `ConflictKind::Retargeted` with its own EN/RU dialog
  (Cancel + Reload from Disk only; no overwrite; "did not write to the new
  target"). Review fix: a link retargeted to a **missing** target (or to a
  directory, or a changed junction parent) is now also `Retargeted` instead of
  `DeletedExternally`/`IsDirectory`, so "Save Again" cannot create a file at an
  unexpected new target; `logical_target`/`is_retargeted` distinguish a deleted
  file/link from a retargeted link (regression tests: retarget to
  missing/directory, deleted symlink, junction retarget). Reading a link loop
  now has localized `ReadFileError::SymlinkLoop` EN/RU. A Save As retarget race
  for a **different chosen path** now shows the localized
  `save_as_retargeted_message` error instead of offering Reload (which would
  load a foreign link into the current document); a retarget of the document's
  own path keeps Cancel + Reload. The EN/RU strings and pure
  `is_retargeted`/retarget logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  actual race was not injected live, and the Save As retarget race itself is
  not automated. Checks run on the resolved target while the
  logical path stays in the document path, title and messages. Dangling leaf
  links are kept and saving through one (`Absent`/`ConfirmedOverwrite`) creates
  the target if its folder exists; `Match` with a missing, not-retargeted
  target → `Conflict(DeletedExternally)`; missing target folder →
  `ParentMissing`; link loops → `SaveError::SymlinkLoop`; read-only target
  through a link → `SaveError::ReadOnly` with the logical path. Resolution is
  repeated just before replacing; a mismatch → `Retargeted`. `ReplaceFileW`
  errors: Win32 2 → `Conflict(DeletedExternally)` (not `ParentMissing`),
  5/32/33 → `PermissionDenied`, 1175 → `ReplaceRemoveFailed`, 1176 →
  `ReplaceMoveFailed`, 1177 → `ReplaceIncomplete`, other → `Io`; 1175/1176/1177
  keep the temp (`keeps_temporary_file`) with honest EN/RU messages (temp path
  shown without the `\\?\`/`\\?\UNC\` verbatim prefix via `display_path`;
  wording "temporary file"/"во временном файле"), other failures remove the
  temp. `same_file_path` resolves links, compares existing paths by exact
  `fs::canonicalize` result (on-disk case and long name instead of 8.3 alias;
  distinct files in case-sensitive folders stay distinct), treats differing
  existence as different, and falls back to ASCII-case-insensitive comparison
  only when both paths are missing or cannot be canonicalized.
- Known limits (documented, not overclaimed): a link swap between the final
  re-check and `ReplaceFileW`/rename cannot be closed without handle-relative
  NT APIs; an external content change between the second hash check and
  `ReplaceFileW` is best-effort; the absent-target rename can overwrite a file
  that appeared concurrently; the temp file inherits the folder ACL, so a kept
  1175–1177 temp can be broader than a restrictive target DACL.
- Tests/checks: full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28
  (fmt/check/clippy/tests/debug + release build/`cargo audit` 0.23.0 exit 0
  with 0 vulnerabilities and two allowed warnings): `cargo test --locked`
  reports **138 passed** = 81 unit + 35 `file_io` + 16 `recovery` + 6
  `startup`; `--nocapture` prints 11 `SKIP ... Windows error 1314` lines, so
  **127 tests actually executed** locally = 81 unit + 24 `file_io` + 16
  `recovery` + 6 `startup`. **11 file-symlink test bodies skipped locally** on
  this non-admin machine: dangling symlink, deleted symlink, symlink loop,
  retarget to directory, read-only target, retarget to missing, retarget
  existing, cross-folder symlink, relative symlink, Save As over symlink,
  symlink save; the 11 are not verified locally. The helper fails closed under
  `CI`/`GITHUB_ACTIONS`; public CI run `52206337057` and release workflow build
  job `161450786533` passed `cargo test --locked`, so the 11 did not skip there
  and ran in CI (inferred; raw CI logs require GitHub sign-in). Junction
  retarget, hard-link and the single `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`) ran and passed
  locally. A local symlink-capable (Developer Mode/elevated) run remains
  optional. Public release facts: tag `v0.1.1` = `2f5f727`; CI run
  `52206337057` success; release run `52209788540` both jobs success; release
  `v0.1.1` id `500278352` published 2026-12-28T02:55:24Z with 4 assets by
  `github-actions[bot]` (ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`);
  upstream catalog tests with the updated entry passed (13/13 `addons_page`,
  1/1 `who_made_an_addon`); catalog PR #7111 merged 2026-12-28T15:08:44Z
  (merge commit `9af80104`; maintainer comment 2026-12-28T15:09:04Z) and the
  catalog now lists 0.1.1 (experimental). Post-merge public HTTPS 0.1.1
  install/live look/Remove and a real public 0.1.0 → 0.1.1 update remain
  unverified.
  Independent review history: round 1 on base `50229b4` **APPROVE WITH FIXES**
  (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale
  0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the full v0.1.1
  candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording
  findings plus optional LOW fingerprint hardening); all findings addressed and
  final delta re-review confirmed before the local commit; residual risk: the
  11 symlink tests could not execute locally. Details:
  `docs/PROJECT_STATUS.md` "0.1.1 release".

## 7. Packaging, CI and catalog

- **0.1.2 local release candidate (2026-12-29; not published):** `package.bat`
  built `dist\rustypad-0.1.2-x64.zip` locally (7,120,196 bytes, SHA-256
  `bd59802af59b267def2f9e399fd84fd7dbb6d21ed861d6c63b7c508ca65f10ce`;
  `origin: local-build`; exe VERSIONINFO 0.1.2; local-only, never catalog
  values). `addon-check.bat` exit 0: Stage A PASS; Stages B/C `[----]` locally
  (no public `release-metadata.json`; catalog still lists 0.1.1). No
  public release, tag, CI run or catalog entry exists for 0.1.2; the public
  repo/actions workflows are unchanged since 0.1.1. `prepare-addon-entry.ps1`
  parses cleanly in PS 5.1/7 and its offline fixtures pass (including the
  `-LegacyRemovalReviewed` gate for adding `"uninstall": "--uninstall"` to a
  0.1.2 entry; preserves `locales.zh-Hans`/other fields; byte-identical outputs
  PS 5.1/7). **Do not add `uninstall` to the live catalog entry before
  maintainer coordination** on the legacy-host hazard (see top section).
- Official 0.1.0 package name: `rustypad-0.1.0-x64.zip`; official 0.1.1 package
  (published 2026-12-28): `rustypad-0.1.1-x64.zip` 6,575,782 bytes, SHA-256
  `dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e`. Local
  `package.bat` build for 0.1.1 (re-ran 2026-12-28 after the README/screenshot
  refresh): 6,579,126 bytes, SHA-256
  `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
  `origin: local-build`, `built_at` 2026-12-28T03:17:25Z; local-only, never
  catalog values (earlier 6,579,007-byte `07595d81...f7f9967` build is
  historical). ZIP root contains `rustypad.exe`, `README.md`, `LICENSE`,
  `THIRD_PARTY_NOTICES.md`.
- Local `scripts/package.ps1` builds the same ZIP for testing and writes
  `package-manifest.json` with `origin: local-build`. Local hashes are never used
  in the catalog.
- `.github/workflows/release.yml` runs on `push` tags `v*.*.*` only and is
  split into two jobs: `build` (`contents: read`, no persisted checkout
  credentials) validates tag == `Cargo.toml` version, checked-out commit,
  remote tag and compare API `GITHUB_SHA...main` (`ahead`/`identical`), runs
  fmt/check/clippy/tests/audit (pinned `cargo-audit` 0.23.0), builds/verifies
  the package, checks `Cargo.lock` unchanged (tracked/diff/status/SHA-256),
  writes `release-metadata.json` (`origin: github-actions`, repository, tag,
  version, commit, run_url, package file/size/sha256) and uploads a 5-file
  `rustypad-release-bundle` artifact; `publish` (only `contents: write`, no
  checkout) verifies the downloaded bundle locally without a token, creates and
  verifies a draft, publishes it (`gh release edit --draft=false`) and
  re-verifies the four assets (ZIP, `.sha256`, `rustypad-256.png`,
  `release-metadata.json`) as `github-actions[bot]`. Publishing is idempotent
  for an already published matching release and fail-closed on mismatch; full
  workflow rerun after publish rebuilds the ZIP with a new hash and fails
  closed; tags/releases are never deleted. Push to `main` never publishes.
  Four vetted official actions are SHA-pinned (checked 2026-12-27).
- Public release `v0.1.0` was built and attached by GitHub Actions on the
  clean-history repo (`thebefast6239/rustypad`, 3 commits; Release run
  `52125424062`, `build` + `publish` both success, 4 assets by
  `github-actions[bot]`: `rustypad-0.1.0-x64.zip` 6,528,740 bytes SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`,
  `.sha256`, `rustypad-256.png`, `release-metadata.json`).
- Catalog entry generation (`scripts/prepare-addon-entry.ps1`) requires the
  public release, verifies author/uploader `github-actions[bot]`, asset URLs,
  CI metadata, downloaded ZIP size and SHA-256, `.sha256` file, ZIP shape
  (exactly the four expected root names, `rustypad.exe` MZ header) and 256×256
  icon; then writes `dist\addons-entry.json`, `dist\addons.patch` and
  `dist\addons.json.new`. **0.1.1 rewrite:** it fetches the latest upstream
  `addons.json`, finds exactly one `rustypad` entry and **replaces it in
  place** — updating only `version`, `files.x64.url`/`sha256`/`size`, and
  release-based `icon` / version-tag `screenshots` URLs when they use the same
  repository release layout — while preserving unrelated entries, key order,
  formatting and other fields (`author`, `by`, `experimental`, `source`,
  `summary`, `description`, `usage`, `locales`, extra fields). It validates
  parsed semantics and byte identity outside the entry, validates that patch
  lines stay inside the entry, and checks `git apply --check`/`git apply`
  byte equality; it fails on a missing or duplicate entry or an unchanged
  catalog. The optional `-UpstreamAddonsPath` parameter is for offline
  patch-generation verification only; release provenance still requires the
  public GitHub release. Offline test with temporary mock release values
  against the audit `addons.json`: **93 PASS/0 FAIL across 7 scenarios** under
  PS 5.1 and 7.7.1 (valid update, missing entry fails, duplicate fails, extra
  fields/locale/arm64 preserved, already up to date fails, malformed JSON
  fails, temp artifacts cleaned). The script is Windows PowerShell 5.1 +
  `core.autocrlf=true` safe (`0635357`) and keeps single backslashes in
  `description`/`usage` paths (`073a5c4`). **Real 0.1.1 run (2026-12-28):** the
  first real run failed on a verification-dir bug (`git apply` inside the
  project worktree silently skipped the patch); fixed (`+26/-4`: temporary
  verify dir runs `git init --quiet`, non-zero exit fails, `Skipped patch`
  rejected; no offline harness in repo). The live run against the public
  `v0.1.1` release exited 0, producing UTF-8 no-BOM/LF gitignored artifacts:
  `dist\addons-entry.json` 2,498 B (SHA-256
  `A41A8FBE459C2D5111C1758A49A593F5237AF3ECC7D96DB212D94A722C50F3AB`),
  `dist\addons.patch` 3,457 B (SHA-256
  `6EDC110DFA40E7BE6B7A3C2FEADE390D8CA04104007D7564D50FFC800894F47D`; 42
  lines, two hunks `@@ -793,7 +793,7 @@` and `@@ -801,20 +801,20 @@`;
  applies cleanly outside a Git repo with `-c core.autocrlf=false` and
  reproduces `addons.json.new` byte-identically; local Git has
  `core.autocrlf=true`), `dist\addons.json.new` / identical `dist\addons.json`
  91,383 B (SHA-256
  `A8D7EE08B7AE152C52DD5DEB7E9B1B971521AD1B367718F773BED2E2C953A054`; 25
  entries, `rustypad` index 23, only entry 23 differs), `dist\PR_TITLE.txt`
  (`rustypad in the add-on list is 0.1.1`) and `dist\PR_BODY.md`; updated entry
  version `0.1.1`, x64 URL `.../download/v0.1.1/rustypad-0.1.1-x64.zip`,
  SHA-256 `dafd1863...0a1c6e`, size `6575782`, icon
  `.../download/v0.1.1/rustypad-256.png`, 4 raw `v0.1.1` screenshots,
  other fields preserved. Catalog PR
  [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was merged
  2026-12-28T15:08:44Z by `gelenmedya` (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9) and
  the catalog now lists 0.1.1 (experimental; fresh 2026-12-29 `main` `fecd741`
  has 29 entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`). Historical 0.1.0 run:
  plain invocation exit 0 against `v0.1.0`, producing
  `dist\addons-entry.json`
  2,699 B (SHA-256
  `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`),
  `dist\addons.patch` 3,165 B (SHA-256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `dist\addons.json.new` 90,073 B (SHA-256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries: 23 upstream unchanged + `rustypad` appended last). That patch was
  merged as PR #7018 (2026-12-27T21:05:44Z; maintainer commit `471d0a4c`
  reformatted the entry; whitespace/apostrophes only). Those 0.1.0 `dist\`
  artifacts are stale for 0.1.1 and must not be used. The files in
  `docs/addons-entry.template.json` and `docs/upstream-addons.patch.template`
  remain only because `addon-check.ps1` requires them; they are historical /
  illustrative placeholders, not submittable, and the patch template no longer
  applies to current upstream `main`.
- Upstream `cargo test -p rf-app --lib addons_page --locked` was run with the
  FINAL regenerated artifacts before the merge in temp shallow clones at
  `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (only `addons.json` changed,
  bytes = `dist\addons.json.new`): exit 0 at both — **13 passed, 0 failed,
  0 ignored** (2889 filtered out at `f93bce69`, compile 10m45s; 2892 at
  `c34d2e7c`); supplementary `cargo test -p rf-app --lib who_made_an_addon
  --locked` 1 passed at both; warnings were pre-existing upstream only. Earlier
  at `fc08c41` with the previous wording revision: 13/13 (2879 filtered out;
  historical). These are generic catalog/list/search/logo/locale checks; they
  do not assert rustypad-specific URL/SHA-256/size (covered by release
  verification and the prepare script). The entry is now in upstream `main`.
  **0.1.1 catalog tests passed (2026-12-28):** in `.agent/upstream-rustyfiles`
  at `fc23e843` with `dist/addons.patch` applied via `git -c core.autocrlf=false
  apply` (working tree only `M addons.json`; 91,383 B, SHA-256
  `A8D7EE08...3A054`, byte-identical to `dist/addons.json.new`):
  `cargo test -p rf-app --lib addons_page --locked` exit 0 — **13 passed, 0
  failed, 0 ignored** (2907 filtered out); `cargo test -p rf-app --lib
  who_made_an_addon --locked` exit 0 — **1 passed, 0 failed, 0 ignored** (2919
  filtered out); warnings pre-existing upstream only; evidence
  `.agent/reports/upstream-catalog-tests-0.1.1.md` and logs
  `upstream-catalog-addons-page.log`, `upstream-catalog-who-made.log`. PR
  #7111 was merged 2026-12-28T15:08:44Z and the catalog now lists 0.1.1
  (experimental). Fresh upstream check 2026-12-29: `main` =
  `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237); `addons.json` 107,547
  bytes, SHA-256
  `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
  entries, `rustypad` index 23, last `rustytree`, entry equal to
  `dist/addons-entry.json`; `docs/addons.md` (171 lines, 10,612 bytes, SHA-256
  `BBEF445422AF1A2F06B12E8A0E121684603219CB7B48BF2C1C7D9DFA47C9CB02`) added
  the Start-menu shortcut rule (`name` must be a valid file name; no own
  Start/HyperSearch shortcut) — no impact on rustypad; releases API rate-limited
  (403), latest stable/prerelease not re-queried on 2026-12-29.
  `docs/ADDON_SUBMISSION.md` is kept as the historical 0.1.0 PR record plus the
  merged 0.1.1 catalog update section.

## 8. Isolated local integration test

`test-addon.bat` (`scripts/test-addon.ps1`) prepares `dist\test-addon`:

- Copies the installed RustyFiles `current` folder (or chosen `-RustyFilesExe`)
  into `dist\test-addon\rustyfiles-copy` so the main install is untouched.
- Creates an empty isolated config `dist\test-addon\rustyfiles-config` and a
  rustypad config `dist\test-addon\rustypad-config`.
- Writes a local `addons.json` manifest containing one `rustypad` entry whose
  `files.x64.url` is the local ZIP path and whose SHA-256 and size are computed
  from the local ZIP, with no remote icon/screenshot URLs (no network needed).
- Launches the copied RustyFiles with `RUSTYFILES_CONFIG_DIR`,
  `RUSTYFILES_ADDONS_MANIFEST`, `RUSTYFILES_MULTI_INSTANCE=1` and
  `RUSTYPAD_CONFIG_DIR` set. Because RustyFiles starts rustypad as its child,
  spawned rustypad inherits `RUSTYPAD_CONFIG_DIR` too, keeping settings and
  recovery isolated.
- The default local manifest uses a local file path in the manifest instead of a
  public HTTPS release asset; it verifies the real installer UI, SHA-256/size
  checks, launch, live look sync, removal and recovery. With `-SkipPackage
  -PublicEntry dist\addons-entry.json` the same isolated stand uses the real
  public HTTPS release URL/SHA-256/size from the entry.

Real isolated verification performed on this machine (details in
`docs/PROJECT_STATUS.md` and `docs/ADDON_COMPLIANCE.md`): local-manifest install
via real RustyFiles add-on store copy, Open with `--theme/--lang` and
`RUSTYFILES_LOOK`, live theme Light/Dark/Black, accent, text size and material
(Solid/HyperGlass) changes, Remove ending a running rustypad with unsaved text,
recovery restore after Remove, and a simulated 0.1.0→0.1.1 local update via
manifest refresh. **Public HTTPS verification (2026-12-27):** using
`scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json` and
an isolated copy of installed RustyFiles `1.3.5-nightly.20261225.g71619f2`
under `dist\test-addon` (main RustyFiles untouched): real Settings → Add-ons
card (Community · thebefast6239, Experimental, Windows) → Install downloaded
the ZIP from the public HTTPS release, RustyFiles checked SHA-256 against the
entry and fetched the logo; installed exactly `rustypad.exe`, `README.md`,
`LICENSE`, `THIRD_PARTY_NOTICES.md`; `installed.json`
`{"version":"0.1.0","exe":"rustypad.exe"}`; card showed "Installed 0.1.0",
4 screenshots loaded, "v0.1.0 MIT 6.5 MB". Open launched the installed exe with
`--theme system --lang system` and `RUSTYFILES_LOOK`; dark `look.json` (theme
dark, material mica, accent `#4CC2FF`), English UI; typed
`Public HTTPS release check: unsaved text ✓` via `WM_CHAR` → title
`*Untitled - rustypad`, status Modified, recovery snapshot written (UTF-8 ✓
preserved). Modifying isolated `addons\look.json` dark/mica → light/solid →
dark/mica switched the running app live within ~1 s each time, preserving the
unsaved text. Remove while rustypad had unsaved text: RustyFiles waited and
terminated rustypad (window gone ~5 s), UI returned to `Install`, recovery
snapshot preserved outside the add-on folder; two runtime-locked files
(`rustypad.exe`, `THIRD_PARTY_NOTICES.md`) remained in the add-on folder on
disk right after Remove because the process was exiting (upstream nuance, not
a data-safety issue). Standalone relaunch with isolated `RUSTYPAD_CONFIG_DIR`
offered "Unsaved text recovered"; Enter/Restore restored the exact text as a
new modified untitled document; handoff wrote the new-PID snapshot then removed
the old source snapshot (single record). A real version-to-version update
through a second public release was **not** tested (only the earlier local
same-bytes 0.1.0→0.1.1 manifest simulation).

**0.1.1 local-fixture isolated stand (2026-12-28; separate `dist\test-addon`
copy and configs, custom automation in ignored `.agent/`; used the local
`dist\rustypad-0.1.1-x64.zip` build, not the published 0.1.1 package even
though `v0.1.1` was later published):**

- Public `v0.1.0` install via the public HTTPS entry (0.1.0, SHA-256
  `d1d6b8…`, size 6,528,740): `installed.json` 0.1.0, exe under isolated
  `addons\rustypad\0.1.0`; Open typed unsaved text with recovery snapshot;
  appearance settings planted before update.
- Local update simulation 0.1.0 → 0.1.1 via a local manifest pointing at
  `dist\rustypad-0.1.1-x64.zip` (local build, not the public release):
  `installed.json` 0.1.1, old 0.1.0 folder removed, `settings.json` bytes and
  recovery snapshot preserved, new 0.1.1 exe present.
- Open 0.1.1: new exe launched, recovery dialog offered the old snapshot;
  Enter restore wrote a new-pid snapshot with the same text, title `*Untitled`;
  `look.json` present/valid in isolated add-ons folder.
- Remove via RustyFiles while 0.1.1 ran with unsaved text: process ended,
  add-on folder removed, `settings.json` and recovery snapshot preserved.
- Standalone extracted 0.1.1 after Remove: recovery offered/restored; opened
  Unicode+space file `заметка с пробелами.txt`, typed `!`, Ctrl+S saved
  (`!start`), title clean; standalone save/open works.
- Appearance sync after update: extracted 0.1.1 in standard add-on layout
  (`addons\rustypad\0.1.1\rustypad.exe` + `addons\look.json`), fresh config,
  launched without `RUSTYFILES_LOOK`; dark look sampled `27,27,27`, then edited
  `look.json` to light -> `255,255,255` after ~1.3 s (live follow works).
- Default-editor integration is not implemented (upstream limitation), so no
  integration test exists; the `text_editor_path` manual workaround behavior is
  documented in §3.2 (upstream spawn failure only logs a warning).
- The full owner-guided `test-addon-lifecycle.bat` was **not** run end to end;
  the automated stand covered the equivalent 0.1.0 install/open/local
  update/remove/recovery/standalone steps. A real **public** 0.1.0 → public
  0.1.1 update and public HTTPS install/live look/Remove with the published
  0.1.1 package are not verified and remain owner/manual now that 0.1.1 is
  published. The local update must not be described as a verified public
  release update.

Additional local scripts (do not replace public HTTPS verification):

- `test-addon-lifecycle.bat` (`scripts/test-addon-lifecycle.ps1`): owner-guided
  semi-automated verifier strictly under `dist\test-addon` (isolated configs,
  single local manifest `dist\test-addon\addons.json`, local package zip plus a
  byte-identical copy named for the next patch version — derived from
  `Cargo.toml`, currently `rustypad-0.1.2-x64.zip` for a 0.1.1 → 0.1.2 local
  Update simulation; stops only processes under `dist\test-addon`; writes
  `dist\test-addon\lifecycle-report.json` with `origin: local-simulation`).
  Full interactive flow needs owner clicks (press Not Now/Escape on the kept
  standalone snapshot dialog during the update phase).
- `test-recovery-e2e.bat` (`scripts/test-recovery-e2e.ps1`): automated
  real-process recovery check using Win32 window messages in an isolated
  `%TEMP%\rustypad-recovery-e2e-<guid>` config; not part of `check.bat`/CI;
  passed 8/8 twice locally on 2026-12-27/28 for 0.1.1 and **11/11** on
  2026-12-29 for 0.1.2 (`E2E_RECOVERY_OK`).
- `test-tabs-e2e.bat` (`scripts/test-tabs-e2e.ps1`, new in 0.1.2): automated
  real-process tabs check (11/11, `E2E_TABS_OK`) in an isolated temp config.
- `test-ui-e2e.bat` (`scripts/test-ui-e2e.ps1`, new in 0.1.2): 25 checks in six
  phases (F10 menus/settings, Select All refocus, find/replace confirm/save,
  look language de→fr live + font dialog keyboard, recovery manager
  restore/delete/Alt+D/close, session notice UIA Escape); requires an
  interactive desktop, not in `check.bat`/CI; **25/25 on the final 0.1.2
  build (`E2E_UI_OK`, no flakes/retries, all processes stopped)**; earlier
  25/25 on the `bd37eb3` build (PS 5.1 ×2, `.bat`, PS 7.7.1).

**0.1.2 integration checks (2026-12-29; local, isolated where applicable):**

- Host patch `integration/rustyfiles-editor.patch` rebased to `bf12bb79`
  (commit `64d4a40`): `git apply --check` clean in a temp clone, rustfmt parse
  OK; standalone gate logic confirms 0.1.0/0.1.1 skip `uninstall`, 0.1.2 only
  exact `--uninstall`, none/other argument error. **Full host crate
  compile/tests NOT run** (network unavailable; blobless clone incomplete).
- `scripts/test-addon.ps1`, `test-addon-lifecycle.ps1`,
  `prepare-addon-entry.ps1`: 0 parse errors in PS 5.1 and 7.7.1;
  `prepare-addon-entry.ps1` offline fixtures pass in both (details in
  `docs/PROJECT_STATUS.md` and top section).
- `--uninstall` isolated (`RUSTYPAD_CONFIG_DIR` set) twice: exit 0, no
  window/process, config unchanged, real HKCU untouched; real registry
  registration/uninstall not live-verified.
- Startup/Open file errors: startup errors close the launch window on
  OK/Enter/Escape/window close; in-session Open errors keep the document.
  **Final build real GUI checks PASS 28/28** (single missing path
  Enter/Escape/OK/WM_CLOSE/X EN; multi-path both orders with valid tab open,
  one localized error, modal WM_CLOSE ignored, dismiss keeps doc editable,
  Don't Save exits 0 original unchanged; RU quick pass). Honest limit: native
  File→Open dialog failure not automated (in-session message path covered by
  multi-path batch error + structured-notice tests; body verified visually,
  not as a UIA text node).
- Final QA on the 0.1.2 build (`73584a0`): ALL PASS, no defects — final E2E
  tabs 11/11, recovery 11/11, UI 25/25 (`E2E_UI_OK`); de-DE discard recheck
  9/9 + fr-FR spot-check PASS; curated 18 owner screenshots staged in local
  `dist\screenshots-0.1.2\` (tracked `docs/screenshots/` remain 0.1.1 until
  owner approval).
- No real public 0.1.2 release/catalog test exists; public HTTPS 0.1.1
  install/Open/live look/Remove and a real public 0.1.0 → 0.1.1 update remain
  unverified from 0.1.1.
