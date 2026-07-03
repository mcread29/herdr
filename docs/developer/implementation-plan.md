# Trellis implementation plan

Status: Phases 0-4 complete; Phase 5 remaining

This plan turns the Trellis product roadmap into actionable development phases. Each phase should land in small, reviewable changes while preserving Herdr's current terminal runtime until an explicit migration step replaces it.

## Phase 0: product lock and migration decisions

Status: Complete. The product direction, compatibility policy, implementation inventory, and test baseline are recorded before broad code changes.

Goal: make the Trellis direction implementable by resolving compatibility and naming decisions before broad code changes.

### Milestone 0.1: compatibility policy

Deliverables:

- Decide whether Trellis is a compatibility-preserving evolution or a hard rebrand.
- Define how existing Herdr config, state, sockets, and sessions are treated.
- Document which names remain as aliases during the transition.
- Record the decision in an ADR: [ADR 0002](../adr/0002-trellis-compatibility-policy.md).

Acceptance criteria:

- The policy answers binary name, config path, state path, socket path, API naming, and session migration questions.
- The policy identifies any user-visible breaking changes.
- Implementation phases below can reference one policy instead of reopening the question.

### Milestone 0.2: implementation inventory

Deliverables:

- Audit current code for user-facing Herdr strings and multiplexer-first concepts.
- Identify current persistence files and socket/API surfaces.
- Identify the modules that own workspace, pane, tab, server, and agent state.
- Produce a short migration map from current modules to target Trellis entities: [Phase 0 implementation inventory](phase-0-inventory.md).

Acceptance criteria:

- Every planned rename or model change has a known owner module.
- High-risk surfaces are listed before edits begin: persistence, protocol, session restore, handoff, agent detection, and UI input state.

### Milestone 0.3: test baseline

Deliverables:

- Name the characterization tests that protect existing runtime behavior.
- Add missing tests for session identity or persistence if the current suite does not cover them.
- Confirm the validation baseline before phase 1 starts: [Phase 0 test baseline](phase-0-test-baseline.md).

Acceptance criteria:

- There is a known green baseline.
- Any intentional test gaps are documented with the phase that will close them.

## Phase 1: rename and product shell

Status: Complete for the compatibility-preserving product shell.

Goal: introduce Trellis product language without changing deep runtime behavior more than necessary.

### Milestone 1.1: public naming shell

Deliverables:

- Update user-facing app copy from multiplexer-first Herdr positioning to workspace-first Trellis positioning where the compatibility policy allows.
- Add Trellis names to help text, onboarding, about/version surfaces, and docs references.
- Keep required Herdr aliases for existing commands, paths, and automation.

Acceptance criteria:

- Existing supported Herdr commands still work unless the compatibility ADR explicitly says otherwise.
- New Trellis-facing copy consistently describes repo workspaces and worktree environments.
- No runtime session behavior changes are included in this milestone.

Implemented:

- Root CLI help, completion metadata, and first-run onboarding copy now describe Trellis as a workspace-first terminal IDE on the Herdr-compatible runtime.
- The supported binary, release names, config paths, state paths, sockets, and existing command names remain Herdr-compatible per ADR 0002.

### Milestone 1.2: command naming transition

Deliverables:

- Add or reserve Trellis command names for opening workspaces, switching worktrees, and launching shells.
- Keep old command names as aliases when required by compatibility policy.
- Update command help to prefer workspace outcomes over pane mechanics.

Acceptance criteria:

- Users can discover the new vocabulary from CLI help or in-app command lists.
- Existing scripts using old command names continue to work when aliases are promised.
- Command tests cover alias behavior.

Implemented:

- Added `herdr open` and `herdr shell` as workspace-shell aliases for the existing workspace creation path.
- Added `herdr workspace open` as an alias of `herdr workspace create`.
- Added `herdr worktree switch` as an alias of `herdr worktree open`.
- Added CLI dispatch and completion-spec tests for the Trellis aliases.

### Milestone 1.3: documentation sync

Deliverables:

- Update unreleased docs under `docs/next/` only when current behavior changes.
- Keep planning docs under `docs/` aligned with implemented phase status.
- Add release-note draft entries for user-visible naming changes.

Acceptance criteria:

- Stable public docs are not updated for unreleased behavior.
- Planning docs clearly distinguish implemented behavior from intended behavior.

Implemented:

- Updated unreleased CLI docs under `docs/next/` for Trellis aliases and terminology.
- Added unreleased changelog entries for the user-visible naming shell.
- Kept stable website docs, root README, release assets, package names, and repository names unchanged.

## Phase 2: repo and worktree discovery

Status: Complete for read-only discovery and summary API.

Goal: make `~/repos` workspace discovery a first-class domain capability without yet attaching runtime sessions to worktrees.

### Milestone 2.1: repos root configuration

Deliverables:

- Add a repos-root setting with default `~/repos`.
- Load and validate the setting through the existing config path.
- Expose the effective repos root to the app state or server API as a workspace fact, not UI-only state.

Acceptance criteria:

- Missing repos root is handled gracefully.
- Invalid or inaccessible repos root produces a clear non-fatal error.
- Tests cover default expansion and configured paths.

Implemented:

- Added `[workspace].repos_root` with default `~/repos`.
- App state stores the expanded effective repos root and reloads it from config.
- `workspace.discover` reports missing/inaccessible roots through diagnostics instead of failing the request.

### Milestone 2.2: repo workspace discovery

Deliverables:

- Implement discovery of repo workspace candidates under the repos root.
- Qualify a candidate only when it contains a bare Git repository and has at least one registered worktree.
- Avoid destructive Git commands; discovery must be read-only.

Acceptance criteria:

- Non-repo directories are ignored.
- Normal non-bare checkouts are ignored or reported according to the documented policy.
- Discovery supports multiple repos and stable sorting.
- Unit tests use temporary fixture repos where practical.

Implemented:

- Discovery scans direct children of the configured repos root.
- A repo workspace qualifies only when `<repo>/.git` is a bare repository and `git worktree list --porcelain` reports at least one worktree.
- Non-repo directories and ordinary checkouts are ignored.
- Fixture tests cover discovery with bare repo workspaces, normal checkout ignores, and nested worktree paths.

### Milestone 2.3: worktree parsing

Deliverables:

- Parse `git worktree list --porcelain` into a typed worktree model.
- Capture absolute path, relative path, branch, detached HEAD, lock/prunable indicators where available.
- Support nested worktree paths such as `init0/dev`.

Acceptance criteria:

- Parser tests cover branch worktrees, detached worktrees, nested worktrees, locked worktrees, and unusual spacing.
- Display names are derived separately from stable identity.
- Discovery does not infer worktrees from directory names alone.

Implemented:

- Extended porcelain parsing to capture `HEAD`, branch, detached, bare, locked/lock reason, and prunable/prune reason state.
- Discovery derives relative display paths from registered worktree paths after parsing Git's porcelain output.
- Directory names alone never create worktree environments.

### Milestone 2.4: workspace summary API/state

Deliverables:

- Introduce `RepoWorkspace` and `WorktreeEnvironment` domain structs or equivalent.
- Add a read-only summary path for discovered repo/worktree state.
- Keep presentation state separate from discovered workspace facts.

Acceptance criteria:

- The TUI can request or compute a workspace list without scanning inside render code.
- Tests can exercise discovery and summaries without PTYs.
- No panes or runtime sessions are migrated yet.

Implemented:

- Added `RepoWorkspace`, `WorktreeEnvironment`, and `WorkspaceDiscoverySummary` domain structs.
- Added read-only `workspace.discover` socket API and `herdr workspace discover` CLI wrapper.
- Discovery is pure filesystem/Git read behavior and does not attach or migrate panes, runtime sessions, layouts, or persisted state.

## Phase 3: worktree environments and runtime attachment

Goal: attach panes, tasks, agents, and layouts to repo + worktree identity while preserving existing unscoped sessions during migration.

### Milestone 3.1: identity model

Status: Complete for additive repo/worktree runtime identity fields.

Deliverables:

- Define stable IDs for repo workspaces and worktree environments based on canonical paths plus branch/HEAD metadata where needed.
- Add optional repo/worktree identity fields to runtime sessions or pane ownership.
- Keep old sessions representable as unscoped legacy sessions.

Acceptance criteria:

- Identity does not depend only on display names.
- Nested worktrees do not collide.
- Existing persisted sessions load after the schema change.
- Identity invariants are covered by tests.

Implemented:

- Added `RuntimeWorkspaceIdentity` with repo and worktree IDs derived from canonical paths plus branch or detached HEAD metadata.
- Added optional `runtime_identity` fields to workspace snapshots, pane snapshots, terminal runtime state, and workspace/pane API payloads.
- Old snapshots and current fixtures continue to parse with `runtime_identity: None`, preserving legacy/unscoped sessions.
- Added identity tests for nested worktree non-collision, detached HEAD IDs, old snapshot compatibility, additive persisted fields, and adversarial AppState invariants.

### Milestone 3.2: spawn context

Status: Complete for workspace/tab/pane spawn context.

Deliverables:

- Make new shells/tasks/agents launch in the active worktree directory.
- Store the intended worktree identity alongside the spawned runtime resource.
- Add clear fallback behavior when the worktree path disappears.

Acceptance criteria:

- New panes start in the active worktree.
- Missing/deleted worktrees produce an actionable error instead of silently spawning elsewhere.
- Tests cover spawn command construction without requiring real PTYs where possible.

Implemented:

- Worktree membership now attaches a `RuntimeWorkspaceIdentity` to the workspace and existing pane terminal state.
- New tab, pane split, and layout-spawn paths inherit the active worktree identity and default to the worktree checkout path when no explicit cwd is provided.
- Missing active worktree checkouts now return/report `worktree_missing` instead of falling back to another directory.
- Added pure spawn-context and adversarial membership tests without requiring PTYs.

### Milestone 3.3: per-worktree layout persistence

Status: Complete through workspace-scoped persisted layouts keyed by optional runtime identity.

Deliverables:

- Persist layout state per worktree environment.
- Restore the correct layout when switching back to a worktree.
- Keep legacy layout restore working for unscoped sessions.

Acceptance criteria:

- Switching worktrees does not merge panes from unrelated worktrees.
- Restarting the client/server restores the last known environment correctly.
- Tests cover multiple worktrees in one repo and same branch names in different repos.

Implemented:

- Persisted workspace snapshots now carry optional runtime identity alongside each workspace's tabs and layout tree, so layouts remain scoped to their owning repo/worktree environment.
- Existing unscoped layout restore remains unchanged because `runtime_identity` defaults to `None` on old snapshots.
- Added a no-PTY snapshot round-trip test covering same branch names in different repos, nested worktree paths, distinct pane/tab layouts, and active workspace restore.

### Milestone 3.4: agent/task association

Status: Complete for pane/agent runtime summaries.

Deliverables:

- Associate agent panes and task runners with a worktree environment.
- Show agent/task status in workspace summaries.
- Keep detector logic evidence-based and independent from workspace discovery.

Acceptance criteria:

- Agent status follows the owning worktree environment.
- Runtime status is not derived from user-visible scrollback.
- Existing agent detection tests still pass.

Implemented:

- Pane terminal state carries optional runtime identity, so agent panes spawned in a worktree remain associated with that environment.
- `workspace.discover` now annotates discovered worktree environments with an optional runtime summary for open matching workspaces: workspace id, pane count, tab count, and aggregate agent status.
- Runtime summary aggregation reuses server terminal state and existing agent status rollups; discovery remains filesystem/Git based and does not inspect scrollback.
- A standalone task-runner model/API is not implemented yet, so task-specific status remains future work instead of being inferred from panes.
- Added API discovery coverage for open worktree runtime summaries.

## Phase 4: terminal IDE workflow UI

Status: Complete for the current repo/worktree dashboard, switcher, command menu, and runtime-identity status surfaces.

Goal: reshape the TUI around repo/worktree workflows while preserving real terminal interaction as the main work surface.

Readiness: Phase 4 is implemented on top of the Phase 1-3 backend foundation: read-only workspace discovery, repo/worktree runtime identity, worktree-aware spawn context, scoped persistence, and runtime summaries for open worktrees.

Implementation recommendations captured for Phase 4:

- Treat `workspace.discover` as the initial data source for launcher/dashboard/switcher UI. Do not scan Git or mutate runtime state from render code.
- Keep Phase 4 UI additive. Existing Herdr workspace, pane, tab, and command flows must remain available while Trellis repo/worktree flows become primary.
- Define "open repo workspace" as a selection flow over discovered worktrees, not as a new ambiguous runtime object. If a repo has one worktree, opening the repo may open that worktree directly. If it has multiple worktrees, show the worktree list and make the user choose. If a default/recent worktree is added later, make it explicit and visible.
- Hide unavailable metadata until the server owns it. `workspace.discover` currently has repo/worktree identity plus optional runtime summaries for open worktrees. Dirty worktree counts, last-opened time, and recent/active history need separate backend state or Git-status work before they can be shown reliably.
- Do not introduce a dedicated task-runner UI as if tasks are already a separate runtime concept. Until a task model/API exists, represent running work through panes and agent status, or explicitly label task-related commands as future work.
- Preserve the runtime/client boundary. Repo/worktree facts and actions belong in server/API state; launcher selection, filtering, highlighting, modal visibility, and mouse state belong in the TUI.
- Reuse existing Herdr modal, menu, sidebar, command, and status patterns. Avoid a one-off launcher/dashboard visual system.
- Prefer narrow state-machine tests for launcher/switcher/command-palette behavior before adding PTY-heavy integration coverage.

### Milestone 4.1: workspace launcher

Deliverables:

- Add a launcher surface for discovered repo workspaces.
- Show repo name, discovered worktrees, and currently available runtime summary data such as running pane count and aggregate agent status for open worktrees.
- Reserve UI slots for recent/active worktree, dirty worktree count, and last-opened time only when reliable backend data exists; otherwise hide those fields instead of showing placeholders or guessing from directory names.
- Provide keyboard and mouse actions to open a repo workspace. Opening a repo with multiple worktrees should route to worktree selection; opening a repo with one worktree may open that worktree directly.

Acceptance criteria:

- Launcher works when no repo is open.
- Empty or missing repos root has a helpful empty state sourced from discovery diagnostics.
- Multiple-worktree repos do not pick an implicit target unless a visible default/recent rule has been implemented.
- Rendering remains pure; discovery and mutations do not happen inside render.

### Milestone 4.2: repo workspace dashboard

Status: Complete for workspace.discover/runtime-summary backed dashboard flows.

Deliverables:

- Add a repo-level dashboard showing known worktrees and high-level state.
- Provide actions to open/switch a worktree, create a shell in a worktree, and open in Forker when available.
- Keep destructive Git actions out of the dashboard unless separately designed.

Acceptance criteria:

- Active worktree is visually unmistakable.
- Nested worktree paths are unambiguous.
- Dirty/clean/running/blocked states use text labels, not color alone.

Implemented:

- Multi-worktree repo launcher selection now opens a repo dashboard sourced from the existing `workspace.discover` summary and attached runtime summaries.
- The dashboard lists known worktrees with full paths for nested-path clarity and explicit text labels such as `ACTIVE OPEN`, `OPEN`, `NOT OPEN`, pane counts, and agent status.
- Dashboard actions switch to open worktrees through workspace focus, create shells through the worktree-aware workspace creation path, and report Forker handoff as unavailable until the integration exists.
- Dirty counts, last-opened time, and destructive Git actions remain hidden/absent because no reliable backend data or design exists for them yet.

### Milestone 4.3: worktree switcher

Status: Complete for dashboard-backed switching.

Deliverables:

- Add fast switching between worktree environments.
- Restore the selected environment's layout and runtime context.
- Provide search/filter behavior if the repo has many worktrees.

Acceptance criteria:

- Switching worktrees is a primary flow, not hidden behind generic pane commands.
- Running panes remain attached to their original worktree unless explicitly moved.
- Tests cover state transitions independent of PTYs.

Implemented:

- Added a primary `switch worktree` command-menu action that opens the current repo dashboard with the active worktree selected.
- Switching to an already-open worktree focuses its workspace through the runtime workspace-focus path, preserving panes on their owning worktree.
- Selecting a not-open worktree creates a focused shell through the existing worktree-aware workspace creation path.
- Added narrow state-machine tests for dashboard selection and open-worktree switching without PTYs.

### Milestone 4.4: workspace-aware command palette

Status: Complete for the current global command menu surface.

Deliverables:

- Organize commands around repo/worktree outcomes.
- Add commands such as `open repo workspace`, `switch worktree`, and `new shell in active worktree` using the existing worktree-aware runtime paths.
- Treat `run test task` and `show dirty worktrees` as disabled/future commands until task-runner and Git-attention backend data exists, or implement the required backend state first.
- Keep lower-level pane commands available but secondary.

Acceptance criteria:

- Command names match product vocabulary.
- Disabled commands explain missing context or missing backend capability, for example no active repo/worktree, task runner not configured, or dirty-status data unavailable.
- Keyboard and mouse flows remain first-class.

Implemented:

- The global launcher command menu now lists `open repo workspace`, `switch worktree`, and `new shell in active worktree` as primary workspace outcomes.
- `switch worktree` opens the current repo dashboard when runtime identity is available, otherwise falls back to the repo launcher instead of guessing.
- `new shell in active worktree` uses the active workspace runtime identity and the workspace creation API path; without an active worktree it falls back to repo selection.
- Future task-runner and dirty-worktree commands remain absent because those backend concepts are not available yet.

### Milestone 4.5: status and attention surfaces

Status: Complete for runtime-identity and existing agent-summary data.

Deliverables:

- Add status surfaces for active repo, active worktree, running panes, and blocked/working agents using runtime identity and existing aggregate agent status.
- Add running-task and dirty-worktree status only after those concepts have server-owned backend data; do not infer them from labels, scrollback, or TUI-only state.
- Reuse existing modal/sidebar/status patterns instead of inventing one-off UI.
- Avoid decorative UI that competes with terminal content.

Acceptance criteria:

- The user can always answer: which repo, which worktree, what is running, what needs attention, within the limits of server-owned data.
- Missing status capabilities are either hidden or explicitly explained; they are not represented as false clean/idle states.
- Terminal pane content remains the dominant focus in the worktree environment.
- UI state remains presentation-only and does not become the source of workspace identity.

Implemented:

- Added a lightweight active workspace status overlay showing repo, worktree, and pane count from runtime identity and workspace state.
- The repo dashboard shows open/active text labels, pane counts, and aggregate agent status from `workspace.discover` runtime summaries.
- Dirty-worktree, last-opened, and task-runner status remain hidden until server-owned backend data exists.

## Phase 5: Forker handoff and Git attention

Goal: make the Trellis/Forker boundary feel intentional and useful without turning Trellis into a Git client.

### Milestone 5.1: open in Forker

Deliverables:

- Add a command to open the current repo/worktree in Forker.
- Detect whether Forker is available and show a clear message when it is not.
- Pass enough context for Forker to open the matching repo/worktree view when supported.

Acceptance criteria:

- The command is available from the dashboard, command palette, and active worktree context.
- Failure modes are non-destructive and actionable.
- The integration does not require Trellis to perform Git writes.

### Milestone 5.2: Git attention indicators

Deliverables:

- Show high-level Git attention indicators: dirty, ahead/behind, detached, locked, prunable, conflict-like states if cheaply detectable.
- Link attention states to Forker handoff rather than duplicating full Git workflows.
- Cache or throttle Git reads to avoid UI stalls.

Acceptance criteria:

- Indicators are read-only and cheap enough for routine refresh.
- States include text labels and accessible wording.
- Stale or failed Git reads are visible as unknown/stale, not silently treated as clean.

### Milestone 5.3: shared configuration alignment

Deliverables:

- Decide whether Trellis and Forker share repos-root configuration.
- If shared config is used, define ownership and conflict behavior.
- Document handoff workflows in unreleased docs.

Acceptance criteria:

- Trellis can operate without Forker installed.
- Shared settings, if any, have one source of truth.
- User docs explain when to use Trellis and when to use Forker.

## Cross-phase engineering guardrails

- Keep runtime facts in server/domain state and presentation state in the TUI/client layer.
- Do not mutate app state during render.
- Keep Git discovery read-only until a separately designed Git-write workflow exists.
- Preserve real PTY behavior and session restore across every phase.
- Add characterization tests before broad refactors of identity, persistence, protocol, restore, handoff, or agent authority.
- Prefer `just check` before committing phase work; document any narrower validation.
