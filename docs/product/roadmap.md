# Roadmap

Status: Draft

See [Implementation plan](../developer/implementation-plan.md) for concrete engineering milestones and acceptance criteria for each phase.

## Phase 0: Documentation and product lock

Status: Complete.

Goal: agree on the Trellis direction before code changes.

Deliverables:

- product brief
- workspace model
- IDE model
- Forker relationship
- architecture sketch
- migration plan from Herdr
- rename ADR
- compatibility ADR
- implementation inventory
- test baseline

## Phase 1: Rename and product shell

Status: Complete for the compatibility-preserving shell.

Goal: rename public product surfaces from Herdr to Trellis without changing deep behavior more than necessary.

Implemented work:

- ADR 0002 keeps binary/package/config/state/socket/release names Herdr-compatible for initial Trellis phases.
- Root CLI help and completions introduce Trellis workspace/worktree language.
- Trellis-facing aliases exist for opening workspace shells and switching worktree environments: `herdr open`, `herdr shell`, `herdr workspace open`, and `herdr worktree switch`.
- Unreleased docs and changelog describe the new names while stable public docs remain unchanged.

## Phase 2: Workspace discovery

Status: Complete for read-only API/CLI discovery.

Goal: make `~/repos` repo workspace discovery a first-class concept.

Implemented work:

- repos root setting, defaulting to `~/repos`
- bare repo workspace detection for `<repo>/.git`
- Git worktree discovery through `git worktree list --porcelain`
- typed repo/worktree summary through `workspace.discover` and `herdr workspace discover`
- no pane/session migration yet

## Phase 3: Worktree environments

Status: Complete for additive repo/worktree runtime identity, spawn context, scoped layout persistence, and runtime summaries.

Goal: attach panes, agents, and layouts to repo + worktree identity while preserving legacy/unscoped sessions.

Implemented work:

- optional repo/worktree runtime identity on workspaces, panes, terminal state, snapshots, and API payloads
- new tabs, panes, and layout-spawn paths rooted in the active worktree checkout
- clear missing-worktree errors instead of silently spawning elsewhere
- workspace-scoped persisted layouts keyed by optional runtime identity
- `workspace.discover` runtime summaries for open matching worktrees, including pane count, tab count, and aggregate agent status

Not yet implemented:

- a standalone task model/API
- dirty/ahead/behind Git attention summaries

## Phase 4: Terminal IDE workflow

Status: Complete for the current repo/worktree launcher, dashboard, switching, command menu, and runtime-identity status surfaces.

Goal: make Trellis useful as a daily IDE-like workspace.

Implemented work:

- repo workspace launcher sourced from `workspace.discover`
- repo dashboard showing known worktrees, open/active text labels, pane counts, and aggregate agent status
- primary worktree switching through the dashboard without moving panes between worktrees
- workspace-aware global menu actions for `open repo workspace`, `switch worktree`, and `new shell in active worktree`
- active repo/worktree/pane-count status overlay

Not yet implemented:

- Forker handoff
- task presets or a standalone task-runner UI
- dirty-worktree/last-opened/recent metadata surfaces

## Phase 5: Forker handoff

Goal: make the Forker/Trellis split feel intentional.

Likely work:

- open repo/worktree in Forker
- Git attention indicators
- optional shared config for repos root
- documented handoff workflows
