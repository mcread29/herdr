# Quickstart

Status: Draft; describes intended behavior, not implemented behavior.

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

Planned default behavior:

```bash
trellis
```

Trellis opens a workspace launcher showing repo workspaces discovered under `~/repos`.

## 3. Choose a repo workspace

Select a repo such as `herdr`. Trellis shows its worktrees, high-level Git state, and any running environments.

## 4. Choose a worktree

Select a worktree such as `init0/dev`. Trellis restores that worktree's terminal layout and running tasks.

## 5. Work inside the environment

Start shells, editors, test runners, servers, logs, and coding agents. These resources belong to the selected worktree environment.

## 6. Use Forker for Git operations

When you need to stage, commit, inspect diffs, push, pull, or perform branch operations, use Forker as the dedicated Git workbench.
