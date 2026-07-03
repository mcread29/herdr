# Quickstart

Status: Draft; reflects the current Trellis repo/worktree workflow where implemented.

## 1. Organize repos under `~/repos`

Trellis expects repo workspaces like this:

```text
~/repos/herdr/
  .git/
  main/
  init0/dev/
```

The repo root is a bare Git repository. Worktrees live below it.

## 2. Open Trellis

The compatibility-preserving binary is still `herdr`:

```bash
herdr
```

Use the global launcher/menu to open the repo workspace launcher. The launcher shows repo workspaces discovered under the configured repos root, defaulting to `~/repos`.

## 3. Choose a repo workspace

Select a repo such as `herdr`. If it has one worktree, Trellis can open it directly. If it has multiple worktrees, Trellis opens the repo dashboard so you can choose explicitly.

## 4. Choose a worktree

Select a worktree such as `init0/dev`. The dashboard shows known worktrees with explicit labels such as `ACTIVE OPEN`, `OPEN`, or `NOT OPEN`, plus pane counts and aggregate agent status for open worktrees.

Opening an already-open worktree switches to its existing workspace. Opening a not-open worktree creates a new shell rooted in that checkout.

## 5. Work inside the environment

Start shells, editors, test runners, servers, logs, and coding agents. New tabs and panes in a worktree environment default to the active checkout. Running panes stay attached to their owning worktree unless you explicitly move or close them.

## 6. Use Forker for Git operations

When you need to stage, commit, inspect diffs, push, pull, or perform branch operations, use Forker as the dedicated Git workbench. Direct Forker handoff from Trellis is planned for Phase 5 and is not implemented yet.
