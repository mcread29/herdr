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

Goal: attach panes, tasks, agents, and layouts to repo + worktree identity.

Likely work:

- active repo/worktree state
- per-worktree layout persistence
- spawn commands rooted in the active worktree
- high-level Git state summary
- worktree switcher

## Phase 4: Terminal IDE workflow

Goal: make Trellis useful as a daily IDE-like workspace.

Likely work:

- task presets
- common pane templates
- agent pane visibility by worktree
- command palette organized by workspace actions
- status surfaces for running tasks and dirty worktrees

## Phase 5: Forker handoff

Goal: make the Forker/Trellis split feel intentional.

Likely work:

- open repo/worktree in Forker
- Git attention indicators
- optional shared config for repos root
- documented handoff workflows
