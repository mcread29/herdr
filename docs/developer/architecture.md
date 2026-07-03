# Architecture

Status: Draft

## Architectural direction

Trellis should evolve Herdr's persistent terminal runtime into a workspace-first runtime model.

The current multiplexer concepts are still useful, but they should become lower-level building blocks under repo/worktree identity.

## Proposed layers

```text
Product/UI layer
  workspace launcher
  repo dashboard
  worktree environment UI
  command palette

Workspace domain layer
  repos root discovery
  repo workspace model
  worktree model
  workspace state summaries

Runtime layer
  sessions
  panes
  PTYs
  tasks
  agents
  detach/reattach

Platform/integration layer
  filesystem
  git CLI reads
  process spawning
  optional Forker handoff
```

## Core entities

### RepoWorkspace

Represents one bare repo root under `~/repos`.

Current fields:

- stable id derived from the repo path
- absolute path
- display name
- bare Git directory path
- discovered worktrees

Future fields, once backed by server-owned data:

- remote summary, if known
- last opened worktree

### WorktreeEnvironment

Represents one Git worktree checkout and its Trellis runtime state.

Current fields:

- stable id derived from full worktree path plus branch/HEAD metadata
- absolute path
- relative path from repo root when available
- branch or detached HEAD
- locked/prunable indicators from Git worktree porcelain
- optional runtime summary for open worktrees, including workspace id, pane count, tab count, and aggregate agent status

Future fields, once backed by server-owned data:

- git state summary beyond worktree-list metadata
- task ids

### RuntimeSession

Represents long-lived runtime state managed by the server.

Current fields:

- optional owning repo workspace id
- optional owning worktree environment id
- panes and terminal runtime state
- agent lifecycle/detection state through existing pane/agent runtime

Future fields, once a task model exists:

- tasks
- task lifecycle state

## Git access

Git is currently queried read-only for repo/worktree discovery. Git writes remain intentionally limited to existing explicit worktree-management commands and should be designed separately for any new workflow.

Current Git source-of-truth reads:

- worktree list
- branch/HEAD
- bare/locked/prunable worktree metadata

Future Git reads, once cached/throttled backend state exists:

- clean/dirty state
- ahead/behind state, when available cheaply

## Compatibility policy

[ADR 0002: Trellis compatibility policy](../adr/0002-trellis-compatibility-policy.md) defines how existing Herdr state maps into Trellis during initial implementation:

- Old sessions restore as legacy/unscoped sessions.
- The supported binary remains `herdr` while product direction docs use Trellis.
- Config and state remain in existing Herdr paths; no automatic path migration happens in early phases.
- Socket paths and existing API names remain stable; new workspace-aware APIs are additive and versioned through the existing protocol rules.

## Guardrails

- Do not attach runtime state to display names only.
- Do not make UI state the source of truth for repo/worktree identity.
- Do not run destructive Git commands as part of discovery.
- Do not break persistent terminal behavior without a migration path.
