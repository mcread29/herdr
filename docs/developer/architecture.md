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

Important fields:

- absolute path
- display name
- remote summary, if known
- discovered worktrees
- last opened worktree

### WorktreeEnvironment

Represents one Git worktree checkout and its Trellis runtime state.

Important fields:

- absolute path
- relative path from repo root
- branch or detached HEAD
- git state summary
- layout id
- running task ids
- agent pane ids

### RuntimeSession

Represents long-lived runtime state managed by the server.

Important fields:

- owning repo workspace id
- owning worktree environment id, when applicable
- panes
- tasks
- lifecycle state

## Git access

Git should be queried for workspace facts, especially worktree lists and status summaries. Git writes should be intentionally limited and designed separately.

Use Git as source of truth for:

- worktree list
- branch/HEAD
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
