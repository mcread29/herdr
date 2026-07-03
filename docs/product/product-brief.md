# Product brief

Status: Draft

## Product purpose

Trellis is an opinionated workspace-first terminal IDE for developers who organize projects under `~/repos` as bare git repositories with one or more worktrees.

Trellis opens a repo workspace, understands its worktrees as branch environments, and provides persistent terminal panes, agent panes, logs, and project context around the active worktree. A standalone task-runner model remains future work. It is not merely a terminal multiplexer with workspace features; the workspace is the app's primary object.

## Rename

The Herdr codebase is being reworked into Trellis.

The name Trellis better matches the new product shape: a structure that supports many growing branches, keeps them organized, and gives each workstream a stable place to live.

## Target users

- Developers working across multiple local repositories under `~/repos`.
- Developers using bare repo roots with git worktrees for branch isolation.
- Developers running terminal-native editors, test runners, servers, and coding agents.
- Developers who want IDE-like project continuity without giving up real terminals.

## Product principles

1. **Workspace first.** Repo and worktree identity come before panes, tabs, or processes.
2. **Opinionated layout.** The `~/repos/<repo>` bare-root/worktree convention is a feature, not a generic edge case.
3. **Real terminals remain core.** Trellis should preserve Herdr's real PTY rendering and persistence strengths.
4. **Branch environments are durable.** Each worktree can have its own remembered layout, panes, agents, and shell history context. Task-specific state is future work.
5. **Git state is visible, not owned.** Trellis should surface worktree and branch state, but Forker remains the dedicated Git operations workbench.
6. **Fast switching beats generic configuration.** Common workspace actions should be first-class and low-friction.
7. **Agents are workspace resources.** Agent panes belong to a repo/worktree context and should be visible in that context.
8. **No surprise repo mutations.** Trellis should not create, delete, move, reset, or merge worktrees without explicit user intent.

## Primary workflows

- Discover repositories under `~/repos`.
- Open a repo workspace such as `~/repos/herdr`.
- See all known worktrees for that repo.
- Switch to a worktree such as `main`, `dev`, or `init0/dev`.
- Restore that worktree's terminal layout and running panes.
- Start shells, editors, servers, test loops, and agents inside the active worktree.
- See high-level runtime state across the repo, including open/active worktrees, pane counts, and aggregate agent status.
- Future Phase 5 work will add Git attention indicators and direct Forker handoff.

## Non-goals for the first rework

- Replacing Forker as the primary Git client.
- Becoming a generic project manager for arbitrary directory layouts.
- Hiding terminals behind simulated widgets.
- Building a full graphical IDE editor.
- Requiring cloud accounts or telemetry.

## Success criteria

Trellis succeeds when opening `~/repos/<repo>` gives a better daily development home than manually juggling shells, tmux sessions, and ad hoc worktree directories, while still preserving real terminal behavior and local-first control.
