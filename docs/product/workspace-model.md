# Workspace model

Status: Draft

## Canonical local layout

Trellis is designed around this machine's repository convention:

```text
~/repos/
  <repo-name>/
    .git/              bare repository metadata
    <worktree>/        git worktree checkout
    <group>/<worktree>/ optional nested worktree checkout
```

Examples:

```text
~/repos/herdr/
  .git/                bare repo
  main/                worktree for branch main
  init0/dev/           worktree for branch dev

~/repos/forker/
  .git/                bare repo
  dev/                 worktree for branch dev
  git-workflow/        worktree for branch git-workflow
```

## Terms

- **Repos root:** the directory containing all managed repo workspaces. Default: `~/repos`.
- **Repo workspace:** one child of the repos root, for example `~/repos/herdr`.
- **Bare root:** the repo workspace directory whose `.git` directory is a bare Git repository.
- **Worktree:** a checkout registered by `git worktree` under the repo workspace.
- **Worktree environment:** Trellis state attached to one repo + one worktree, including panes, tasks, agents, and layout.
- **Workspace session:** the running/persisted Trellis session for a repo workspace.

## Discovery rules

Trellis discovers workspaces by scanning the configured repos root for directories that are Git bare repositories.

A directory qualifies as a Trellis repo workspace when:

1. It is under the configured repos root.
2. It contains a bare Git repository.
3. `git -C <repo-root> worktree list --porcelain` reports one or more worktrees.

Trellis discovers worktrees from Git, not by guessing from directory names. The directory tree is the convention; `git worktree list --porcelain` is the source of truth.

## Identity

Stable identity should be based on:

- Repo workspace path.
- Worktree path.
- Git branch, when attached to a branch.
- Git HEAD, for detached worktrees.

Display names can be derived from paths and branches, but persistence should not rely only on display names.

## Nested worktrees

Nested paths such as `init0/dev` are valid worktree paths. Trellis should display the full relative path when needed to avoid ambiguity.

## Expected git ownership

Trellis currently reads Git state for workspace awareness:

- branch name
- HEAD
- worktree path
- locked/prunable state

Future cached/throttled Git attention work may add:

- dirty/clean summary
- ahead/behind summary

Trellis should treat destructive or complex Git operations as explicit workflows and should not duplicate Forker's role by default.

## Initial assumptions

- Default repos root is `~/repos`.
- Repo workspaces are local filesystem paths.
- Bare repo roots are intentional.
- Worktrees live under the repo workspace root.
- Worktree layouts are persisted separately by runtime identity when available.

## Later questions

- Should additional repos roots be supported?
- Should non-bare repositories be importable as read-only or unsupported?
- Should repo naming be path-based only, or can aliases be configured?
