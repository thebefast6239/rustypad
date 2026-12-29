# rustypad Autonomous Engineering System V2

This document describes the permanent engineering agent setup for rustypad
("**rustypad Agent Team**") inside the installed OpenCode Desktop. It records
what is actually configured, which real OpenCode V2 mechanisms are used and
which limits are honest limitations rather than guarantees. Project rules stay
in `AGENTS.md`; the Russian owner guides (`OWNER_GUIDE.md`,
`docs/FIRST_RELEASE.md`, `docs/MANUAL_TESTING.md`) are local-only and ignored by
Git.

## 1. Installed runtime researched before configuration

Verified on this machine on 2026-12-27:

- **OpenCode Desktop** `1.1.1` (`ai.opencode.desktop`, direct install under
  `%LOCALAPPDATA%\Programs\ai.opencode.desktop`).
- Bundled runtime / CLI `opencode v2.6.7` (`opencode-cli.exe`,
  `opencode-cli.version` = `2.6.7`; also `@opencode/cli` 2.6.7 present from
  environment tooling).
- Configuration used is the **V2 schema** (`$schema:
  https://opencode.ai/config.json` as documented for V2), not V1 fields:
  - `default_agent`, `permissions` (list of `{action, resource, effect}`),
    `policies` (`tool.use` hard denies), `experimental.subagent_depth`;
  - Markdown agents in `.opencode/agents/<id>.md` with YAML frontmatter
    `description`, `mode` (`primary`/`subagent`), `color`, `permissions`; body
    is the agent's system prompt;
  - Markdown commands in `.opencode/commands/<name>.md` with frontmatter
    `description`, `agent`; body is the prompt template (`$ARGUMENTS`, `$1`...);
  - Skills in `.opencode/skills/<id>/SKILL.md` with frontmatter `name`,
    `description`;
  - Project `AGENTS.md` is loaded as project instructions alongside agent
    prompts, skills and references.
- V1 fields (`agent`/`agents` directory name for definitions, `permission`,
  `prompt`, `subagent` as an action name, `bash`, `task`, `tools`, `maxSteps`,
  `disable`, `mode` top-level file) are **not** used. The runtime's resolved
  agent list was checked with `opencode debug agents` / `opencode debug config`.
- Checked applicability of the field names for runtime 2.6.7: V2 uses
  `agents` (JSONC map / `.opencode/agents/` directory), `system` (JSONC) or
  the Markdown body (no `prompt` field), `permissions` (not `permission`),
  `subagent` action (not `task`), `shell` action (not `bash`), `steps`
  (supported positive step limit, not set on our roles), `disabled`
  (supported on JSONC agents, not used), `hidden`, `default_agent`, `mode`
  (`primary`/`subagent`/`all`), `description`, `color` (`#RRGGBB`), `model`
  (omitted to inherit), optional `name`/`request`. Our files use V2 fields;
  `steps`/`disabled`/`hidden`/`request` are not needed for this team.
- Runtime checks confirmed `default_agent = orchestrator`,
  `experimental.subagent_depth = 1`, 24 policy statements loaded (at the
  baseline check time; later increased to 35 with maximum-autonomy
  permissions — see §5 and §14), all ten custom agents discovered, eight
  skills rescanned and discovered, and command definitions noticed by the
  server file watcher.

## 2. Architecture: Hub-and-Spoke

One primary **orchestrator** (Engineering Lead) is the single interface to the
owner and the only agent allowed to commit. Nine specialists are subagents.
Delegation depth is exactly one: the runtime is configured with
`experimental.subagent_depth: 1`, and every custom subagent denies the
`subagent` action, so a specialist cannot start its own children. The
orchestrator may call only the nine named specialists (its `subagent` rules
deny `*` first, then allow each specialist ID); built-in `build`, `plan`,
`general`, `explore` are not used as team members.

```text
Owner (Russian, plain language, product decisions, manual testing, pushes)
  └─ orchestrator (primary, default agent, Engineering Lead, local commits)
       ├─ upstream-guardian  RustyFiles/upstream compatibility specialist
       ├─ researcher         verified API/dependency/Windows research (read-only)
       ├─ architect          decomposition/risks (read-only)
       ├─ designer           ecosystem UI/UX spec + bounded UI write scope
       ├─ engineer           production Rust/GPUI implementation
       ├─ qa                 reproduction/tests/checks/manual checklist
       ├─ reviewer           strict read-only independent diff review
       ├─ release            CI/packaging/audit/catalog prep (no publication)
       └─ docs               docs/owner guide/skills facts/changelog
```

### Files

| Path | Purpose | Git |
| --- | --- | --- |
| `opencode.jsonc` | Project OpenCode V2 config: default agent, depth, shared permissions, hard-deny policies | tracked |
| `AGENTS.md` | Permanent project/team operating rules for every agent | tracked |
| `.opencode/agents/*.md` | Ten role definitions (orchestrator + nine subagents) | tracked |
| `.opencode/commands/*.md` | Eleven orchestrator slash-command workflows | tracked |
| `.opencode/skills/*/SKILL.md` | Eight on-demand specialized skills | tracked |
| `.agent/state.json`, `.agent/current-task.md`, `.agent/reports/` | Local task state, session IDs, intermediate reports | **ignored** |
| `docs/AGENT_SYSTEM.md` | This architecture/operations document | tracked |
| `docs/UPSTREAM_TRACKING.md` | Verified upstream commit/versions/impact | tracked |
| `docs/PROJECT_STATUS.md` | Actual project stage and verified evidence | tracked |
| `OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`, `docs/MANUAL_TESTING.md` | Russian owner guides and checklists (OpenCode workflow, first release, manual testing) | **ignored** (local only) |

## 3. Roles

| ID | Mode | Write model | Core responsibilities | Primary skills |
| --- | --- | --- | --- | --- |
| `orchestrator` | primary (default) | Full tracked project files except sensitive files; local `git add`/`git commit`; no publication | Understand owner, classify, plan, delegate minimal team, control write lock, verify evidence, fix loop, docs, local commits, Russian report | `rustyfiles-upstream`, `testing`, `release` as needed |
| `upstream-guardian` | subagent | Read-only by default; bounded edit only for its integration/doc files when explicitly assigned | Track RustyFiles main/releases, `docs/addons.md`, `addons.json`, look/CLI/material/GPUI/rf-glass contract, visual direction, install/open/update/remove, packaging/catalog | `rustyfiles-upstream`, `hyperglass`, `ui-design` |
| `researcher` | subagent | Strictly read-only | Verify exact API/version/signature/features/platform/source before code uses them; compare approaches; root-cause research | `gpui`, `hyperglass`, `windows`, `testing` |
| `architect` | subagent | Strictly read-only | Decomposition, module boundaries, state ownership, risks, plan, acceptance criteria, test scenarios; keep rustypad light | `gpui`, `testing` |
| `designer` | subagent | Read-only by default; bounded UI/asset edit only with exclusive assignment | Ecosystem-native visual identity, palette/typography/density/states, real visual verification, accessibility/DPI | `ui-design`, `gpui`, `windows`, `hyperglass` |
| `engineer` | subagent | Bounded production code/tests/config scope | Implement/fix Rust and GPUI code, tests, safe file handling, API verification, relevant checks | `gpui`, `hyperglass`, `windows`, `data-safety`, `testing` |
| `qa` | subagent | Tests only (`tests/**`) in assigned scope; no production edits | Reproduce bugs, regression/integration tests, baseline checks, isolated stand, honest manual checklists | `testing`, `data-safety`, `windows`, `rustyfiles-upstream` |
| `reviewer` | subagent | Strictly read-only | Independent review of actual diff: correctness, data safety, recovery, races, unsafe, Windows API, deps/licenses, upstream/API accuracy, tests/docs | `data-safety`, `testing`, `rustyfiles-upstream`, `hyperglass`, `windows` |
| `release` | subagent | Bounded CI/scripts/packaging/release files | Cargo.lock/toolchain/audit, GitHub Actions, packaging, SHA-256/size, catalog entry/patch prep, licenses; never publishes | `release`, `testing` |
| `docs` | subagent | Documentation/root markdown/docs/skills facts/templates | Keep public English docs, `AGENTS.md`, skills facts, changelogs and Russian owner guides truthful; never production code/configs | relevant domain skill |

The role prompts in `.opencode/agents/` and `AGENTS.md` are the source of
behavior. Do not ask the owner which specialist to use; the orchestrator
chooses the minimal sufficient team.

## 4. Delegation protocol

Every delegated task is self-contained (child sessions start with fresh
context): Task ID, goal, context, role, verified sources, current phase,
allowed scope/files, forbidden actions, dependencies, acceptance criteria,
required checks, expected result. Child results come back through the real
OpenCode `subagent` mechanism and background child sessions; the orchestrator
waits for and verifies actual results against files/commands. It never invents
session IDs or reports, and never presents its own work as an independent
subagent result. If a previous child session is unavailable, a fresh child is
created with enough context. If delegation is unavailable at runtime, the
orchestrator states the limitation and uses a sequential fallback, which is
not called independent review.

## 5. Permissions, policies and honest enforcement limits

OpenCode merges OpenCode's base policy (`*` allow etc.), then top-level
`permissions`, then agent `permissions`; **last matching rule wins**. Then
`policies` (`tool.use`) hard-deny matching permission checks even if an agent
rule or saved approval would allow them.

### Shared baseline (`opencode.jsonc`) — maximum autonomy, no `ask`

- `read *`, `shell *` (covers local commands including Windows PowerShell),
  `external_directory *`, `webfetch *` and `websearch *` are **allow**. There
  are no project `ask` rules; ordinary reads, edits, shell/PowerShell, Cargo,
  tests, builds, network research and local Git run without confirmation.
- OpenCode's built-in base policy still prepends `ask` rules for `read *.env`
  and `read *.env.*`; the later project `read * allow` overrides them (last
  match wins). Effective reads never prompt; instructions still forbid reading
  secrets unnecessarily and storing document text/secrets anywhere.
- `browser`, `generate_image` and `generate_video` are hard-denied globally
  (deny never prompts).
- `execute` (Code Mode) is denied in **every custom agent**: its JavaScript
  runtime has `fetch()` and could bypass shell/policy checks. Built-in
  fallback agents (`build`, `plan`, etc.) are not part of the team and the
  orchestrator cannot launch them.
- Role-specific shell allowlist entries are not needed and were removed:
  global `shell * allow` covers `cargo fmt`, `git add/commit`, owner `.bat`
  scripts, `powershell`, `pwsh`, `cargo`, `rustc`, `rustup`, local Git, test
  runners and other local commands.
- Orchestrator edit denies remain for `.env*`, `*.pem`, `*.key`, `.git/**`
  (edits through tools); read access is allowed without prompts.

### Role-specific real restrictions

- `researcher`, `architect`, `reviewer`: `edit * deny` — cannot modify files.
- `qa`: `edit * deny` then allow `tests/**` only.
- `engineer`: `edit * deny` then allow `src/**`, `tests/**`, `vendor/**`,
  `assets/**`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `build.rs`.
- `release`: `edit * deny` then allow `.github/**`, `scripts/**`, `*.bat`
  (root), release/catalog docs/templates, `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml`, `THIRD_PARTY_NOTICES.md`.
- `docs`: `edit * deny` then allow root `*.md`, `docs/**`,
  `.opencode/skills/**`, GitHub issue/PR templates. Docs does not edit agent
  prompts/configs/commands or production code.
- `upstream-guardian`: `edit * deny` then allow its bounded domain:
  `src/look.rs`, `src/theme.rs`, `src/materials.rs`, `src/cli.rs`,
  `src/i18n.rs`, `src/settings.rs`, `vendor/**`, `Cargo.toml`, `Cargo.lock`,
  `docs/UPSTREAM_TRACKING.md`, `docs/INTEGRATION.md`,
  `docs/ADDON_COMPLIANCE.md`. Default mode is research read-only; prompt
  forbids editing unless orchestrator assigns exclusive write scope.
- `designer`: `edit * deny` then allow `src/app.rs`, `src/theme.rs`,
  `src/assets.rs`, `src/i18n.rs`, `assets/**`. Same exclusive-assignment rule.
- All custom subagents: `question * deny` (return questions/blockers to the
  orchestrator), `subagent * deny` (no recursion), `execute * deny`.
- Orchestrator: `subagent * deny` then allow only the nine specialist IDs;
  cannot launch built-ins or itself.

### Hard-deny policies (35 statements)

`opencode.jsonc` `policies` with `action: tool.use` hard-deny direct shell
commands (they fail closed without prompting):

- Publication/remote mutation: `git push *`, `git -C/-c * push *`,
  `git.exe push *`, `gh *` / `gh.exe *`, `cargo publish *`,
  `git send-email *` / `git request-pull *`, `git remote
  add/set-url/remove/rm *`.
- Destructive history/filesystem/system: `git reset --hard *`, `git clean *`,
  `git reflog expire *`, `git filter-branch *`, `Remove-Item *-Recurse*`,
  `rm -rf *`, `rm -fr *`, `rd /s *`, `rmdir /s *`, `diskpart *`,
  `shutdown *`, `Restart-Computer *`, `Stop-Computer *`, `reg delete *`,
  `reg add *`.
- Shell HTTP publication-bypass guard: `curl *`, `curl.exe *`,
  `Invoke-RestMethod *`, `Invoke-WebRequest *`, `irm *`, `iwr *`, `wget *`.
  Network research/reads use the allowed `webfetch`/`websearch` tools; Cargo
  and Git network operations run through the allowed shell.

Patterns ending in ` *` also match the bare command per V2 docs. Policies apply
after agent rules and saved approvals.

### What is NOT guaranteed

- Runtime permissions/policies are **not a complete security sandbox**: shell
  runs with the owner's user authority, and with `shell * allow` arbitrary
  non-denied local commands execute without prompts. Scripts, aliases, encoded
  commands, APIs invoked indirectly, or unanticipated syntax can bypass
  pattern checks; command filtering alone is not a sandbox. The team must also
  follow instructions (no publication, no destructive commands, owner approval
  for risky operations, never touch unrelated uncommitted work).
- V2 permissions are static per agent, not dynamically granted per task. The
  bounded write permissions of `upstream-guardian`/`designer` do not
  technically prove "only when assigned"; the orchestrator's exclusive write
  control plus role prompts implement that rule. The "single writer" lock is
  an instruction/protocol mechanism, not a filesystem lock.
- The runtime exposes no hard concurrency limit or token/cost budget setting
  in the fields used; max three active children is an orchestrator policy.
- We do not claim a technical guarantee that every possible publication path
  is blocked; we claim the supported mechanisms are configured and verified
  for the tested direct cases, and the owner remains the only publisher.

## 6. Parallelism and write authority

- Multiple readers may work in parallel (upstream check, API research,
  architecture, UI analysis, read-only review, test coverage audit).
- By default only **one writer** modifies the working tree: orchestrator waits
  for the current writer to finish before handing write scope. Worktrees are
  not introduced unless a concrete parallel implementation benefit justifies
  the complexity; no multiple heavy Cargo builds in the same `target/`.
- Do not start independent review on an unstable diff. QA, Docs and Release are
  writers when they edit files and follow the same single-writer rule.

## 7. Models

- No agent pins a `model`; V2 subagents inherit the parent session's model when
  none is configured. This works with one configured provider/model and does
  not hard-code provider or model IDs or require extra subscriptions.
- Optional future routing (strong reasoning for architecture, strong coding
  for implementation, fast model for research/docs, independent model for
  review) may be added only after the owner confirms providers/models actually
  available in the installed runtime. Do not change providers/authorization or
  model settings without permission.
- No hard token/expense limit mechanism is claimed; only subagent depth 1,
  minimal team selection and optional `steps` if later needed.

## 8. Local task state and session recovery

Local directory `.agent/` is ignored by Git (never commit it; it holds no
secrets/tokens/document contents, only task metadata and reports):

- `state.json`: `task_id`, original owner request, task type, base Git HEAD,
  phase, acceptance criteria, assigned specialists, active child session IDs,
  subtask statuses, write owner, affected files, check results, defects,
  blockers, next action, updated date.
- `current-task.md`: human-readable short task summary.
- `reports/`: intermediate reports; the orchestrator aggregates before
  reporting to the owner and does not dump raw subagent output into chat.

Phases: `IDLE`, `PLANNING`, `RESEARCHING`, `IMPLEMENTING`, `VERIFYING`,
`REVIEWING`, `FIXING`, `DOCUMENTING`, `READY_FOR_OWNER`, `BLOCKED`, `FAILED`,
`CANCELLED`. Only the orchestrator updates state (ordinary file write, no
special daemon); update safely (write temp + rename if desired, never store
secrets). Do not require all phases for tiny tasks. `state.json` is not
absolute truth: on every new session/`/resume`, the orchestrator reads
`AGENTS.md`, `docs/PROJECT_STATUS.md`, relevant `UPSTREAM_TRACKING.md`, local
state, checks `git status`, current HEAD/diff, reconciles against actual
files/Git, and continues. Old child sessions are not assumed alive after
Desktop closes; restart fresh specialists with context when needed. Never
delete uncommitted changes automatically.

## 9. Quality Gates (summary)

Gate 0 Baseline → Gate 1 Upstream (fresh when relevant; mandatory for `/addon`,
`/sync-upstream`, `/release`) → Gate 2 API verification → Gate 3
Implementation → Gate 4 Automated Verification → Gate 5 Independent Review →
Gate 6 Documentation → Gate 7 Owner Handoff. Repair loop: classify → root
cause → assign → fix → re-run checks → re-review; max three failed attempts on
one cause, then stop/involve researcher or architect/record blocker. Never
weaken tests or hide warnings. Evidence categories are always separated:
automated test, real GUI check, simulation, owner manual check, unverified.
Full details in `AGENTS.md`.

## 10. Skills (8, on-demand)

`rustyfiles-upstream`, `gpui`, `hyperglass`, `windows`, `data-safety`,
`testing`, `release`, `ui-design` — stored in `.opencode/skills/<id>/SKILL.md`.
They are not pasted into every prompt; agents load relevant ones with the
`skill` tool. Keep verified facts/sources current as ordinary maintenance; do
not store unverified guesses as facts. Agent prompts/configs are not changed
automatically.

## 11. Commands (11, all coordinated by orchestrator)

File-based V2 commands in `.opencode/commands/`:
`/develop`, `/fix`, `/polish`, `/sync-upstream`, `/addon`, `/audit`, `/verify`,
`/release`, `/status`, `/resume`, `/team-check`.
Every command sets `agent: orchestrator` so OpenCode switches the session to
the Engineering Lead when invoked. Ordinary plain-language requests work
without slash commands. If a command mechanism is unavailable in some client,
its workflow is still described in the command file/docs and can be requested
in plain language.

- `/develop <feature>` — full feature cycle with upstream/API/design/implementation/tests/review/docs/commit.
- `/fix <bug>` — reproduce, root cause, minimal fix, regression test, review.
- `/polish <goal>` — RustyFiles-native visual/UX improvement with fresh upstream check.
- `/sync-upstream` — mandatory fresh upstream diff/adaptation/tests/review/docs.
- `/addon` — mandatory fresh full add-on compatibility audit/adaptation.
- `/audit` — read-only project/team audit, no fixes.
- `/verify` — automated checks + independent review of current state/diff.
- `/release` — local release preparation only, never external publication.
- `/status` — report current state/active task without production edits.
- `/resume` — recover/continue unfinished task from docs, Git and local state.
- `/team-check` — safe static + runtime smoke check of the agent system.

## 12. Desktop limitations and owner workflow

- `default_agent: orchestrator` applies to new sessions that have not stored
  another agent. Existing conversations keep their stored agent/model; create
  a new chat or select `orchestrator` in the agent picker. Commands with
  `agent: orchestrator` switch to it.
- Skills, commands and agents are discovered by the running runtime; config
  changes were observed live. Some clients may still need a new session or
  reopening the project for a changed default agent; static verification is
  not a substitute for a runtime delegation check.
- Subagents run in background child sessions of the live OpenCode runtime; if
  Desktop/app is closed, they do not continue working and no 24/7 monitoring
  is promised. There is no scheduled/background service for upstream polling.
- No global OpenCode permission/agent rules were added: the team is
  project-scoped in this repository. The existing global `cli.json`
  `session.permissions: autoaccept` is an application setting and does not add
  project `ask` rules; the global `opencode.jsonc` holds only the unrelated
  Excalidraw MCP server entry and no permissions.
- Maximum-autonomy tuning removed all project `ask` rules (`read`, `shell` incl.
  PowerShell, `external_directory`, `webfetch`, `websearch` allow; role shell
  allowlists removed). Base `.env` read asks remain in OpenCode's built-in
  base list but are overridden by the later `read * allow`; effective checks
  show allow for every team agent, with read-only edit denies and publication/
  destructive hard-deny policies preserved. Runtime probe evidence is recorded
  in `docs/PROJECT_STATUS.md`; temporary logs live only in ignored `.agent/`.
- The runtime delegation checks used the installed `opencode-cli.exe` 2.6.7
  attached to the running Desktop service. The Desktop composer's slash-menu
  popup itself was not clicked programmatically; command files were discovered
  by the server watcher (`command.updated`), and the same commands are
  documented as plain-language workflows in the local, Git-ignored
  `OWNER_GUIDE.md`.
- Owner steps are in the Russian section "Работа с rustypad через OpenCode
  Desktop" in the local, Git-ignored `OWNER_GUIDE.md`.

## 13. Changing the system

Changes to agents, prompts, permissions, policies, skills structure, commands,
or orchestration rules require a separate explicit task and owner approval for
architectural/permission changes. Ordinary maintenance may update verified
facts, links and dates in skills/docs (e.g. via `docs` within its scope) and
must keep `AGENTS.md`, this document and the local owner guides consistent. Do
not
add background services, Docker, external orchestrators, databases, vector
stores, required MCP servers, Python/Node daemons or auto-publishing.

## 14. Verification record

Verified on 2026-12-27 in this installed OpenCode Desktop 1.1.1 / runtime
2.6.7 environment:

- **CONFIGURATION READY** — achieved. Project config, ten roles, shared/role
  permissions, 35 hard-deny policies, eight skills, eleven commands and
  ignored `.agent/` state are present and valid. `opencode debug config`
  resolved `default_agent = orchestrator`, `experimental.subagent_depth = 1`,
  `policies = 35`; `opencode debug agents` listed orchestrator (`primary`) and
  all nine subagents with expected modes/merged permissions; server log
  confirmed eight skills rescanned and command update events; repository check
  counts: 10 agents, 11 commands, 8 skills, `.agent/` ignored by Git.
- **RUNTIME VERIFIED** - achieved. A real orchestrator session (title
  "Baseline audit and team smoke", started via
  `opencode run --agent orchestrator --auto` with the installed runtime)
  delegated through the real subagent tool to four specialists and received
  real results: `upstream-guardian`, `researcher`, `qa`, then `reviewer`. A
  separate real `reviewer` probe session had no write/edit tool available and
  its harmless `gh --version` command was rejected with
  `permission.rejected: Blocked by configuration policy`; no probe file was
  created. No destructive or real publication operation was used to test
  prohibitions. Temporary session IDs and raw reports are kept only in the
  Git-ignored `.agent/reports/` and `.agent/state.json`.
- **Maximum-autonomy verification (2026-12-27)** - achieved. `opencode debug
  config` reports 0 project `ask` rules and 35 hard-deny policies. An
  orchestrator session started via `opencode run --agent orchestrator`
  **without `--auto`** ran `git status`, PowerShell `Get-ChildItem`,
  `cargo --version`, read `.agent/reports/.env.probe` (proving the built-in
  `.env` ask is effectively overridden), wrote an ignored probe file and
  delegated to a real `researcher` child that read both files; every tool
  completed with no permission prompt/Allow/rejection and exit 0. Static
  last-match evaluation of all 10 agents showed no effective `ask`/unset for
  ordinary read/edit/shell/PowerShell/Cargo/external/network actions, while
  read-only roles still deny edit and publication/destructive policies still
  deny (fail closed, no prompt). Details in `docs/PROJECT_STATUS.md`; raw
  logs only in ignored `.agent/reports/`.
- **BASELINE VERIFIED** — achieved read-only, with separate statuses for what
  is verified. Fresh upstream check confirmed RustyFiles `main`
  `9a1166957b35c23dea776cad9b525fff773bba34` (29 commits after pinned
  `d8a815d...`; latest stable `v1.3.4`; add-on rules/look v1/catalog schema
  unchanged). Researcher confirmed pins/API presence/patch necessity/audit
  warnings. QA actually re-ran all seven automated commands (all exit 0; 87
  tests passed; audit 0 vulnerabilities, 2 allowed unmaintained warnings).
  Reviewer reported 1 BLOCKER, 1 HIGH, 1 MEDIUM, 4 LOW, 3 SUGGESTION — the
  data-safety BLOCKER/HIGH were **open at baseline** (not fixed in the setup
  task): `recovery::remove_all` cross-instance snapshot deletion and the
  post-restore 900 ms snapshot gap/silent write failure. They were addressed in
  the pre-release hardening task recorded below (see also
  `docs/PROJECT_STATUS.md` and the ignored `.agent/reports/baseline-audit.md`).

Manual/owner-only checks still not performed during the baseline task: Desktop
composer visual click-through, real GUI material/DPI/Cyrillic/IME checks,
`package.bat`/`test-addon.bat`/`addon-check.bat` in that audit, public
CI/tag release and public HTTPS RustyFiles install verification.

### Pre-release hardening record — 2026-12-27 (append; history above kept)

- **Upstream fresh check (2026-12-27 ~07:25 UTC):** RustyFiles `main`
  `11c2033d1ac856f548b64429a601d7ed9e0a987b` (21 commits ahead of
  `9a116695...`, 50 ahead of pinned `d8a815d...`); no add-on contract changes;
  Remove uses `TerminateProcess(handle, 1)` and Update does not kill a running
  old generic add-on; latest stable still `v1.3.4`. Details in
  `docs/UPSTREAM_TRACKING.md`.
- **Final automated gate (orchestrator, after all code/CI/script/doc changes):**
  `check.bat` exit 0 — fmt check, `cargo check --all-targets --locked`, clippy
  `-D warnings`, tests (**115 passed**: 75 unit + 18 `file_io` + 16 `recovery`
  + 6 `startup`), `cargo build --locked`, `cargo build --release --locked`,
  `cargo audit` (pinned 0.23.0; exit 0; 0 vulnerabilities; same two allowed
  unmaintained warnings `paste 1.0.15`, `ttf-parser 0.25.1`). Final
  `package.bat` rebuild passed (6,528,611 bytes, SHA-256
  `f325a8b788013e50d5638515f44e7751c063f41558542307d480cb312b32e22e`; local
  only); `addon-check.bat` Stage A PASS (recorded before the public release;
  see the public-release record below); `test-addon.bat -SkipPackage` prepared
  the isolated stand from the final ZIP
  and launched the copied RustyFiles (guarded process stopped);
  `test-recovery-e2e.bat` passed 8/8 via `.bat` (`E2E_RECOVERY_OK`). See
  `docs/PROJECT_STATUS.md`.
- **Recovery hardening:** `recovery::remove_all` removed; record-identity
  checked removal (`remove_record_checked`), `handoff_restore` writes+flushes
  new snapshot before removing the offered source, 900 ms trailing + 2 s
  max-interval timer, synchronous pre-prompt flush, surfaced write/cleanup
  errors (status bar, unsaved prompt warning, inline dialog errors EN/RU),
  startup stale-temp salvage/cleanup. Verified by 16 integration tests
  (`tests/recovery.rs`, real child PIDs) and by the real-process
  `test-recovery-e2e.bat` script (8/8 twice, `E2E_RECOVERY_OK`; negative `-Exe`
  path fails cleanly).
- **Release/CI hardening:** invalid old `release.yml` fixed; two-job `build`
  (read-only) + `publish` (`contents: write` only) workflow with tag-on-main
  compare check, remote tag SHA check, robust `Cargo.lock` check, 5-file
  bundle artifact, idempotent fail-closed publish; four vetted official actions
  SHA-pinned; `cargo-audit` 0.23.0 pinned in CI and local scripts
  (`setup.ps1`/`check.ps1`/`common.ps1`). Locally validated: YAML parse,
  PS 5.1/7.7 AST of embedded blocks, temp-dir metadata/bundle run with the real
  local package + negative cases, local bundle verification, mocked-`gh`
  publish step across 9 scenarios. **First real GitHub Actions run
  (2026-12-27, pre-clean history):** CI succeeded; the release `build` job
  succeeded (checks, package, 5-file bundle artifact uploaded); the `publish`
  job downloaded/verified the bundle then failed on a draft-asset public-URL
  check (draft assets use draft/untagged URLs). Fixed: draft check no longer
  requires public tag URLs (they are verified after publishing) and the publish
  step emits `::error title=Release publish failed::...`. That pre-clean run is
  historical only; the clean-history runs below succeeded.
- **Owner-guided lifecycle verifier:** `test-addon-lifecycle.bat`
  (`scripts/test-addon-lifecycle.ps1`) isolated under `dist\test-addon`,
  writes `lifecycle-report.json` (`origin: local-simulation`); PS 5.1/pwsh AST
  parse, helper checks 27/27, timeout smoke path (exit 1, report, cleanup), and
  instruction/warning checks passed. Full interactive flow **not executed by
  agents**; local Update simulation (same bytes 0.1.0 → 0.1.1), not public
  HTTPS. Caveat: press Not Now/Escape on the kept standalone snapshot dialog.
- **Independent review:** no BLOCKER/HIGH; 1 MEDIUM fixed (lifecycle caveat),
  4 LOW addressed (3 code/script/test fixes; 2 s UI-thread cost documented;
  E2E coverage added), 2 SUGGESTION residual (rare PID-reuse test flake; real
  Actions live API unverified). Final state re-checked by orchestrator.
- **Baseline audit findings:** BLOCKER/HIGH recovery items, MEDIUM release
  token split, and SUGGESTIONs (cargo-audit pin, tag-on-main, lock check,
  publish idempotency) fixed; LOW items deferred with rationale (orphan save
  temp files, save cap vs 16 MiB read cap, atomic-replace metadata/EFS note) —
  documented in `docs/PROJECT_STATUS.md` and `docs/ARCHITECTURE.md`.
- **Maximum-autonomy permission update (same day, after the baseline record):**
  `opencode.jsonc` changed from conservative `ask` rules/24 policies to no
  `ask` rules, allow `read *`/`shell *`/`external_directory *`/webfetch/
  websearch and 35 hard-deny policies (added destructive filesystem/system
  denies); redundant per-role shell allowlists removed from
  `orchestrator`/`engineer`/`release` frontmatter; role edit boundaries,
  subagent one-level rule, `execute` denials and hard denies preserved.
  Static last-match check and a runtime probe (real `researcher` child read
  `.agent/reports/autonomy-probe.md` = `AUTONOMY_EDIT_OK` and
  `.agent/reports/.env.probe` = `BASE_ENV_READ_OK` with no prompt/rejection)
  recorded in `.agent/reports/autonomy-config-check.md` and mirrored in
  `docs/PROJECT_STATUS.md`. Not a complete sandbox (see §5). Residual prompt
  wording (`remove_all` concern in `orchestrator.md`, two-action list in
  `release.md`) still awaits a separate system task.
- **Not verified in that pre-release record (later resolved by the public
  release record below where noted):** clean-history GitHub Actions rerun after
  the draft-URL fix and published release assets, public HTTPS RustyFiles
  install/update/remove (install/Open/live look/Remove + recovery verified;
  update via second public release still untested), `prepare-addon-entry.ps1`
  against a real release, final entry upstream `addons_page` test, full
  interactive lifecycle flow, visual review of the new recovery warnings,
  Windows DPI 125/150%, physical Cyrillic/IME, ARM64.

### Public release and catalog record — 2026-12-27 (append; history above kept)

- **Clean-history public repository:** `https://github.com/thebefast6239/rustypad`
  recreated clean (id 1513876191, public, created 2026-12-27T14:47:57Z); `main`
  = 3 commits (`7b4bd9b` → `3d5cb91` → `31ceda6`); `main` = tag `v0.1.0` =
  `31ceda6` at release time. Fresh clone/API audit: only refs `main` +
  `v0.1.0`, 132 paths, no owner guides (`OWNER_GUIDE.md`,
  `docs/FIRST_RELEASE.md`, `docs/MANUAL_TESTING.md`) or `.agent/`, `dist/`,
  `target/`, env/keys/secrets anywhere in history.
- **GitHub Actions (only 2 runs on the clean repo, both success):** CI run
  `52125419364` (push `main`); Release run `52125424062` (tag `v0.1.0`) — `build`
  job `161179747478` and `publish` job `161186198280` both success. Release
  `v0.1.0` (id `499676540`) published 2026-12-27T15:06:22Z by
  `github-actions[bot]` with 4 assets: `rustypad-0.1.0-x64.zip` (6,528,740 B,
  SHA-256 `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`),
  `.sha256`, `rustypad-256.png`, `release-metadata.json`. Old pre-clean runs
  (`52118822362`/`52118855807`) are historical only, not provenance.
- **Script fixes and final catalog artifacts (`0635357` + `073a5c4`, post-tag,
  not in the 0.1.0 archive):** `0635357` made
  `scripts/prepare-addon-entry.ps1` CRLF-safe for Windows PowerShell 5.1 +
  `core.autocrlf=true` and strengthened its ZIP check to exactly the 4 expected
  root names + `rustypad.exe` MZ signature; `073a5c4` fixed single backslashes
  in generated `description`/`usage` paths (`%APPDATA%\rustypad`,
  `%LOCALAPPDATA%\rustypad`, `%APPDATA%\rustypad\settings.json`; raw JSON
  normal `\\` escapes). Final plain invocation exit 0 against the public
  release; deterministic gitignored artifacts: `dist\addons-entry.json` 2,699 B
  (sha256 `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`),
  `dist\addons.patch` 3,165 B (sha256
  `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`; 38 lines,
  hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed) and
  `dist\addons.json.new` 90,073 B (sha256
  `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`; 24
  entries). Upstream `main` advanced during catalog verification: upstream
  `addons.json` at `f93bce69c831abe3babf22aa9fc613f9701aeb69` and unchanged at
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` (87,291 B, sha256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`, 23
  entries, last `rusty-rdc`; new since `fc08c41`: `mrpicker`, `rusty-rdc`);
  patch applies cleanly at both commits and matches `dist\addons.json.new`
  byte-identically, old 23 entries unchanged. Templates are historical/
  illustrative placeholders only.
- **Public HTTPS verification (isolated copy of installed RustyFiles
  `1.3.5-nightly.20261225.g71619f2`; main RustyFiles untouched):** install via
  real add-on card with SHA-256 check and logo fetch, exactly 4 installed
  files; Open; live look dark/mica → light/solid → dark/mica preserving unsaved
  text; Remove with unsaved text (window gone ~5 s, recovery snapshot
  preserved; two runtime-locked files remained on disk after remove because
  the process was exiting — upstream nuance, not data-safety); standalone Restore
  restored exact text via handoff. Real version-to-version update via a second
  public release NOT tested (only local same-bytes 0.1.0→0.1.1 simulation).
- **Upstream catalog tests with final entry:** temp shallow clones of
  `gelenmedya/rustyfiles` at `f93bce69` and `c34d2e7c` with the final regenerated
  `dist\addons.patch` applied — `cargo test -p rf-app --lib addons_page --locked`
  13 passed, 0 failed/ignored at both (2889 filtered out at `f93bce69`, compile
  10m45s; 2892 at `c34d2e7c`); `who_made_an_addon` 1 passed at both; only
  pre-existing upstream warnings. Earlier at `fc08c41` with previous wording:
  13/13 (2879 filtered out; historical).
- **Fresh upstream audit (~15:40 UTC):** `main` = `fc08c41` (577 ahead of
  `11c2033`, 627 ahead of pin `d8a815d`); `docs/addons.md` `52ab3c6c` adds
  optional `locales`; `addons.json` at `fc08c41` 21 entries, last `obriva`
  (later 23 entries, last `rusty-rdc` at `f93bce69`/`c34d2e7c`); contract
  unchanged; no mandatory adaptation; `rf-glass` engine.rs +63/-7, no API
  change, pin kept. No full re-audit was repeated after `fc08c41`; `c34d2e7c`
  had 10 changed non-catalog `rf-*` files.
- **QA controls / reviewer:** at `31ceda6` + `0635357` fmt/check/clippy/test
  (115 passed)/`git diff --check` exit 0; PS 5.1 + pwsh 7.7.1 AST OK; reviewer
  APPROVE (no BLOCKER/HIGH/MEDIUM; LOW docs sync fixed in the docs update; NIT
  optional). At `073a5c4` fmt/clippy/test (115 passed) exit 0; script AST parse
  OK (18,472 B, UTF-8 BOM, 311 CRLF); `git diff --check` clean; reviewer delta
  review APPROVE (flagged only stale docs facts, fixed in the docs update).
- **Post-acceptance (2026-12-27/28):** PR #7018 merged by `gelenmedya` on
  2026-12-27T21:05:44Z (merge commit `c4f5c954`); `rustypad` 0.1.0 is listed in
  upstream `addons.json` as a community add-on marked experimental (24th of 25
  entries at verified `main` `b7be8850` and byte-identical `addons.json` at the
  2026-12-28 audit `fc23e843`, last `dockplay`; maintainer commit `471d0a4c`
  reformatted spacing/apostrophes only; full PR discussion: 3 issue comments, 0
  reviews, no follow-up after merge). `docs/ADDON_SUBMISSION.md` keeps the
  historical 0.1.0 PR record and the 0.1.1 update section (PR #7111 merged
  2026-12-28T15:08:44Z; catalog lists 0.1.1).
- **0.1.1 release (2026-12-28; tag `v0.1.1` =
  `2f5f72737cc555e216760d1d3a391a53a1496925` on `main`; local `main` is 3 docs
  commits ahead of `origin/main`: `0168aa1`, `be6283e`, `b679e91`, not pushed;
  base commit `50229b4` on `d674dd6` plus 0.1.1
  review/release commits; version 0.1.1 in `Cargo.toml`, `Cargo.lock` root
  and `assets/windows/rustypad.rc`; public CI run `52206337057` success;
  release workflow run `52209788540` both jobs success; release id `500278352`
  "rustypad 0.1.1" published 2026-12-28T02:55:24Z with 4 assets by
  `github-actions[bot]`, ZIP 6,575,782 bytes, SHA-256 `dafd1863...0a1c6e`;
  catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111) was
  merged 2026-12-28T15:08:44Z (merge commit
  `9af801044d017ae152193ebc77310580fc39a352`; only `addons.json`, +9/-9) and
  the catalog now lists 0.1.1 (experimental) in Settings → Add-ons; the
  pre-merge PR CI run `52219521222` overall failure was only the pre-existing
  upstream `deny` job on other PRs; maintainer comment 2026-12-28T15:09:04Z
  confirmed the changes and ZIP hash):**
  - Implemented and locally verified: COM
    `IFileOpenDialog`/`IFileSaveDialog` dialogs with `FileDialogError` localized
    modal error (Cancel is `Ok(None)`); **no environment mutation** (the
    earlier `use_default_picker_session` clearing was removed after source
    review because it broke env-isolated instances; `RUSTYFILES_CONFIG_DIR`,
    `RUSTYFILES_INSTANCE`, `RUSTYFILES_MULTI_INSTANCE`, `RUSTYFILES_LOOK`
    untouched); optional RustyFiles picker when its per-user hook is enabled
    (not a documented add-on API; hook bypasses `RUSTYFILES_WINDOWS_DIALOG=1`,
    `RUSTYFILES_DIALOG_OFF=1`; DLL fallback source-verified). Live dialog
    matrix: hook ON Open EN/RU + Save As EN; hook OFF Open EN/RU/Save As EN →
    standard Windows `#32770` dialog; overwrite prompt; opening an existing
    file by row; Cancel/focus; Unicode + spaces; recovery during an open
    dialog; isolated env → picker-only RustyFiles process using the isolated
    config, normal sessions untouched.
  - Save safety: symlink/junction resolution updating the target in place,
    `ReplaceFileW` for existing Windows files (the single preservation test
    `windows_replace_preserves_hidden_ads_acl_and_creation_time` asserts hidden
    and system attributes plus DACL, ADS and creation time), hard links broken,
    retarget conflict including retarget to missing/directory/changed junction
    parent via `logical_target`/`is_retargeted`, localized
    `ReadFileError::SymlinkLoop`, Save As retarget race error
    `save_as_retargeted_message`, error mapping 1175–1177 with kept temp and
    honest messages (temp path without `\\?\` prefix via `display_path`).
    `resolve_target` captures `logical_path` in the same pass, so
    `DiskFingerprint.resolved_target` and `logical_target` come from one
    resolution (load: one `resolve_target` call; after save: the final
    `second` `ResolvedTarget`), with no independent second parent resolution.
    `save_as_retargeted_message` EN/RU strings and pure `is_retargeted`/retarget
    logic are unit/integration tested; the app branch
    (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
    actual race was not injected live, and the Save As retarget race itself is
    not automated. Known limits: link-swap/external-change/absent-target races
    best-effort; temp inherits folder ACL; EFS/owner/SACL not claimed.
  - Full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28:
    fmt/check/clippy; `cargo test --locked` reports **138 passed** = 81 unit +
    35 `file_io` + 16 `recovery` + 6 `startup`; `--nocapture` prints 11 `SKIP
    ... Windows error 1314` lines, so **127 tests actually executed** locally =
    81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; debug + release
    builds; `cargo audit` 0.23.0 exit 0 (0 vulnerabilities, 2 allowed warnings
    `paste 1.0.15`, `ttf-parser 0.25.1`). **11 file-symlink test bodies skipped
    locally** on this non-admin machine and are not verified locally; the
    helper fails closed under `CI`/`GITHUB_ACTIONS`, and public CI run
    `52206337057` + release build job `161450786533` passed `cargo test
    --locked`, so they ran in CI (inferred; raw CI logs require GitHub
    sign-in). Junction retarget, hard-link and the single `ReplaceFileW`
    metadata test passed. `test-recovery-e2e.bat` 8/8 (`E2E_RECOVERY_OK`).
    `package.bat` local build re-ran PASS after the README/screenshot refresh:
    `dist\rustypad-0.1.1-x64.zip`, 6,579,126 bytes, SHA-256
    `76497f26dade5fc8dc16ef65d4d40072d41dbe1ccc04dc827a296302b502c301`,
    `origin: local-build`, `built_at` 2026-12-28T03:17:25Z (never catalog
    values; earlier 6,579,007-byte `07595d81...f7f9967` build is historical).
    `addon-check.bat` exit 0: Stage A PASS; Stages B/C `[----]` locally
    (public release metadata not copied into `dist\`; 0.1.1 entry/patch
    present). Independent review: round 1 on base `50229b4` **APPROVE WITH
    FIXES** (no BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM
    stale 0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the full
    candidate **APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording
    findings plus optional LOW fingerprint hardening); all findings addressed
    and final delta re-review confirmed before the local commit; residual risk:
    the 11 symlink bodies could not execute locally.
  - Isolated stand (custom automation, local fixture): public 0.1.0 install via
    HTTPS entry; local update simulation 0.1.0 → local 0.1.1 ZIP
    (`installed.json` 0.1.1, old folder removed, settings/recovery preserved);
    Open 0.1.1 recovery restore; Remove with unsaved text; standalone 0.1.1
    restore/save (Unicode+spaces); look.json live follow after update (dark
    27,27,27 → light 255,255,255 ~1.3 s without `RUSTYFILES_LOOK`). Local
    simulation only (not the published 0.1.1 package); real public 0.1.0 →
    0.1.1 update and public HTTPS 0.1.1 install/live look/Remove untested;
    full interactive `test-addon-lifecycle.bat` not run end to end.
  - Upstream audit 2026-12-28 (upstream-guardian; historical — superseded by
    PR #7111 merging): `main` = `fc23e843` ("rustyfiles 1.3.5-beta.3"), 15
    commits since `b7be8850`, zero net `.rs` changes; follow-up check
    2026-12-28T03:09:52Z found the same `main` (0 commits since;
    `.agent/reports/upstream-audit-0.1.1-public.md`); `docs/addons.md` unchanged
    since `52ab3c6c`; `addons.json` byte-identical to baseline (91,383 bytes, 25
    entries, rustypad 24th, then still listed 0.1.0, last `dockplay`); no
    contract/`look.json` change; no mandatory adaptation. Fresh 2026-12-29
    check is recorded in the Catalog PR bullet below (`main` `fecd741a`,
    `addons.json` 29 entries, rustypad index 23, last `rustytree`).
    RustyFiles has no generic add-on settings/editor contract
    (`has_settings("rustypad") == false`); the "Use rustypad as the default
    text editor" Settings integration is **not implemented** (manual
    `text_editor_path` workaround only; upstream work needed; owner's Zed
    setting untouched).
  - Catalog tooling: `scripts/prepare-addon-entry.ps1` rewritten to replace
    the existing entry in place (version, x64 URL/SHA-256/size, release-based
    icon/screenshot tag URLs; preserves unrelated entries/fields/formatting;
    validates patch apply byte equality; fails on missing/duplicate/unchanged).
    Offline mock test: 93 PASS/0 FAIL across 7 scenarios under PS 5.1 and
    7.7.1. First real run failed on a verification-dir bug (`git apply` in the
    project worktree silently skipped the patch); fixed (`+26/-4`: `git init`
    verify temp dir, non-zero fails, rejects `Skipped patch`; no offline
    harness in repo). Live run against the public `v0.1.1` release exited 0 and
    generated `dist\addons-entry.json` (2,498 B, SHA-256 `A41A8FBE...50F3AB`),
    `dist\addons.json.new` / identical `dist\addons.json` (91,383 B, SHA-256
    `A8D7EE08...3A054`; 25 entries, `rustypad` index 23, only entry 23
    differs), `dist\addons.patch` (3,457 B, SHA-256 `6EDC110D...894F47D`, 42
    lines, two hunks; applies cleanly with `-c core.autocrlf=false`),
    `dist\PR_TITLE.txt` (`rustypad in the add-on list is 0.1.1`) and
    `dist\PR_BODY.md` (actual VirusTotal link, CI/release run links, ZIP
    SHA-256/size and upstream test results). Owner-supplied VirusTotal link:
    <https://www.virustotal.com/gui/file/dafd186393f9adecbc0b312ba9bcbae8004b3adaa0f9879c7b66e12ea10a1c6e>
    (hash matches the published ZIP; verdict not inspected by agents).
    Upstream catalog tests with the updated entry **passed** in
    `.agent/upstream-rustyfiles` at `fc23e843` with `dist/addons.patch` applied
    (`git -c core.autocrlf=false apply`; working tree only `M addons.json`;
    91,383 B, SHA-256 `A8D7EE08...3A054`): `addons_page --locked` 13 passed,
    0 failed, 0 ignored (2907 filtered out); `who_made_an_addon --locked` 1
    passed, 0 failed, 0 ignored (2919 filtered out); warnings pre-existing
    upstream only; evidence `.agent/reports/upstream-catalog-tests-0.1.1.md`.
  - Catalog PR [#7111](https://github.com/gelenmedya/rustyfiles/pull/7111)
    (opened 2026-12-28T03:48:11Z; title `rustypad in the add-on list is 0.1.1`;
    head branch `thebefast6239:update-rustypad-0.1.1` at `5627d0a`; base `main`
    `fc23e843`; only `addons.json`, +9/-9) was **merged** by maintainer
    `gelenmedya` on 2026-12-28T15:08:44Z (merge commit
    `9af801044d017ae152193ebc77310580fc39a352` = base parent `713e7158` + head
    `5627d0a`; 0 review comments, 0 review submissions, 1 issue comment;
    maintainer comment 2026-12-28T15:09:04Z confirmed the changes since 0.1.0
    and that the ZIP matches its hash). The catalog now lists 0.1.1
    (experimental) in Settings → Add-ons. Pre-merge PR CI run `52219521222`
    had failed overall only from the pre-existing upstream `deny` job
    (`check-linux`, `build-arm64`, `check-linux-app`, `test` and `build`
    succeeded; unrelated PR #7112 same pattern; exact log requires GitHub
    sign-in). Fresh upstream check 2026-12-29: `main` =
    `fecd741a94603deda796feb9a04ae74f13cfcd16` (PR #7237 "RustyTree joins the
    add-on list"); `addons.json` 107,547 bytes, SHA-256
    `F4E9AA7224A1F41BB740D966914D9E0E0D72E5E81F1DA573AC928CF557528548`, 29
    entries, `rustypad` still index 23, last `rustytree`, entry equal to
    `dist/addons-entry.json`; `docs/addons.md` gained the Start-menu shortcut
    rule (no impact on rustypad); releases API rate-limited (403), latest
    stable/prerelease not re-queried on 2026-12-29. Still pending post-merge:
    public HTTPS 0.1.1 install/Open/live look/Remove and a real public
    0.1.0 → 0.1.1 update in an isolated stand; owner manual checks
    (`docs/MANUAL_TESTING.md`: full interactive `test-addon-lifecycle.bat`, DPI
    125/150%, physical Cyrillic/IME, forced GPU/old-Windows fallback, owner
    visual review, ARM64). Local `main` is 3 docs commits ahead of `origin/main`
    (`0168aa1`, `be6283e`, `b679e91`, not pushed). 0.2.0 "Everyday comfort"
    features (tabs, find/replace, line numbers, recent files, font selection,
    drag and drop, larger files) and optional `locales` are planned only.
  - Remaining manual/unverified: full interactive `test-addon-lifecycle.bat`,
    DPI 125/150%, physical Cyrillic/IME, forced GPU/old-Windows fallback, full
    appearance-control click-through, full native dialog visual pass,
    RustyFiles hook unavailable live simulation, public 0.1.0 → public 0.1.1
    update, public HTTPS 0.1.1 install/live look/Remove, ARM64; no code signing.

### 0.1.2 local release candidate record — 2026-12-29 (append; history above kept)

- **Task RUSTYPAD-0.1.2 + owner request for all RustyFiles languages.** Started
  from `90860a1` (7 local commits ahead of `origin/main` at start); final code
  HEAD `73584a0`; version bump `4795261`; local `main` not pushed. The same
  Hub-and-Spoke team/rules/permissions were used unchanged (orchestrator,
  upstream-guardian, researcher, architect, designer, engineer, qa, reviewer,
  release, docs; one-level delegation; single writer at a time; `.agent/` state
  and reports ignored by Git). No agent push/tag/release/PR.
- **Milestones:** M0 research/architecture/UI spec/API check/upstream/baseline
  (`.agent/reports/0.1.2-architecture.md`, `0.1.2-ui-spec.md`,
  `0.1.2-api-check.md`, `0.1.2-upstream.md`); M1 tabs (`dd05528`, split
  `dc38c29`); M2 encodings (`54565ac`); M3 large files (`0855d46`); M4
  find/replace (`9d26887`); M5 editor font/size, line numbers, recents,
  drag-and-drop (`68dcf66`, `e672d10`, wrap fix `044bd75`); M6 session restore
  + recovery manager (`2c18e83`); M7 **DEFERRED** (researcher report
  `0.1.2-m7-decision.md`: no syntax colour contract in `look.json`, Markdown
  own-renderer/UI spec, `gpui-base` TextView rejected; no code; 0.1.3
  candidate); M8 keyboard/a11y/F10 menu/tests/contrast (`d261fa9`, `d85a923`,
  `9e934f5`, `96d5b86`) including owner-requested 49-language localization
  (`5617ea8` core, `4b32b81` app + 47 AI-authored locale catalogs, `2032621`
  safety wording, `73584a0` German delete term); M9 integration fixes, fresh
  upstream check + PR assessment, version bump, docs/package.
- **Review/QA history (honest):** M8a reviewer REQUEST CHANGES (HIGH menu
  activation focus loss, 2 MEDIUM recovery Tab/font pointer focus, LOWs) →
  fixed in `d85a923`; QA found a HIGH Space `WM_CHAR` leak (M8A-D1) → fixed in
  `96d5b86`, QA re-verified all cases PASS on that build. M8 final reviewer
  **APPROVE WITH FIXES** (ButtonDiscard safety wording in he/fr/it/nl/sv/ar and
  weaker locales, LOW docs/bidi/dead branch) → fixed in `2032621`/`73584a0`
  with tests; no final delta re-review of the final tree is claimed here.
  **Final QA on the 0.1.2 build (HEAD `73584a0`; release exe 17,378,304 B,
  VERSIONINFO 0.1.2, SHA-256
  `031589423B3C4B2262D6D452708520748184E615C4929E8F42782AB7C09BA9B0`):
  COMPLETED — ALL PASS, no defects** (German discard recheck 9/9 incl. 125%
  fit + fr-FR spot-check; startup/Open error dismissal 28/28 incl.
  multi-path both orders + RU quick pass; final E2E tabs 11/11, recovery
  11/11, UI 25/25 `E2E_UI_OK`; curated screenshots captured).
- **Verification (local, 2026-12-29):** `check.bat` exit 0; `cargo test
  --locked` reports 480 passed (355 lib + 17 encodings + 41 file_io + 10
  language + 10 recent + 16 recovery + 7 session + 8 settings + 11 startup + 5
  theme_contrast), 11 file-symlink bodies skipped locally (`Windows error
  1314`; 469 executed; public CI not yet run for 0.1.2); final E2E on the 0.1.2
  build: tabs 11/11, recovery 11/11, UI 25/25 (`E2E_UI_OK`, no flakes/retries;
  earlier 25/25 on `bd37eb3`, PS 5.1 ×2, `.bat`, PS 7.7.1); real GUI QA passed
  keyboard/a11y, 49 languages (22/22 scenarios, live
  `de→fr→zh-Hans→ar→ru`, 19 layouts, 49/49 startup smoke), find narrow-scaled
  wrap 28/28, discard wording (de-DE 9/9 on final build; fr-FR spot-check
  PASS); startup/Open error real GUI checks 28/28 on final build (native
  File→Open dialog failure not automated; in-session message path covered by
  multi-path batch error + structured-notice tests; body verified visually,
  not as UIA text node); curated 18 owner screenshots staged in local
  `dist\screenshots-0.1.2\` (tracked `docs/screenshots/` remain 0.1.1 until
  owner approval); local package `dist\rustypad-0.1.2-x64.zip` 7,120,196
  bytes SHA-256 `bd59802a...65f10ce` (local-only; to be updated after local
  ZIP rebuild); `addon-check.bat` Stage A
  PASS, B/C `[----]` locally; M9 integration checks (scripts parse PS 5.1/7,
  offline catalog fixtures incl. `-LegacyRemovalReviewed`, isolated
  `--uninstall` exit 0 with real HKCU untouched, host patch rebased to
  `bf12bb79` with apply check + rustfmt OK but full host compile/tests NOT run);
  fresh upstream check 2026-12-29T17:54–17:58Z (`main`
  `bf12bb7934bb2a8b9bd3da8c176888793aa9997a`, `addons.json` 145,025 B, 34
  entries, `rustypad` index 23 unchanged 0.1.1 with `locales.zh-Hans`, no
  `uninstall`; no generic settings/editor API; no upstream old-host uninstall
  gate; Releases API unavailable; report
  `.agent/reports/0.1.2-pr-assessment.md`).
- **Status:** 0.1.2 is a **local release candidate only** — not pushed, tagged,
  released, published or cataloged; the latest public release/catalog remains
  0.1.1. Owner-only next steps: review, push/tag/release, maintainer
  coordination on the `uninstall` field before any catalog entry adds it,
  `prepare-addon-entry.ps1` against the real release, VirusTotal link, catalog
  tests, public HTTPS/real update verification, catalog PR. Full details:
  `docs/PROJECT_STATUS.md`, `docs/RELEASE.md`, `docs/INTEGRATION.md`,
  `.agent/reports/0.1.2-pr-assessment.md`.
