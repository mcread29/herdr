# Glossary

Status: Draft

## Trellis

The planned workspace-first successor direction for Herdr.

## Repos root

The directory containing managed repo workspaces. Default: `~/repos`.

## Repo workspace

A bare Git repository root under the repos root, such as `~/repos/herdr`.

## Bare root

The `.git` repository at the repo workspace root. It stores Git metadata and registered worktrees but is not itself a normal checkout.

## Worktree

A Git checkout registered with the bare root. Examples: `main`, `dev`, `init0/dev`.

## Worktree environment

The Trellis runtime context for one worktree: layout, panes, shells, tasks, logs, and agents.

## Forker

The companion Git operations workbench used for detailed Git workflows.
