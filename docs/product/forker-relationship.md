# Forker relationship

Status: Draft

## Summary

Forker and Trellis are companion tools with shared repository assumptions but different centers of gravity.

```text
Forker  = Git operations workbench
Trellis = Workspace/runtime IDE
```

Forker is used to manage Git operations for this repo and other repos. Trellis should not try to become Forker.

## Shared assumptions

Both tools can assume the local development model used in `~/repos`:

- repo workspace root under `~/repos/<repo>`
- bare Git repository at the workspace root
- one or more Git worktrees below the root
- branch-oriented workstreams

## Forker owns

- inspecting Git history in depth
- staging and unstaging
- committing
- branch creation and checkout workflows
- fetch, pull, push
- reset, discard, stash, and other risk-bearing Git operations
- detailed diff review
- conflict-focused Git workflows

## Trellis owns

- discovering repo workspaces
- opening and switching worktree environments
- persistent terminal layouts
- running shells, editors, servers, tests, logs, and agents
- showing high-level workspace state
- restoring worktree-specific runtime context
- coordinating terminal-agent work inside the active worktree

## Integration ideas

Initial integration can be simple and local:

- command to open the current repo/worktree in Forker
- display enough Git state to know when Forker attention is needed
- shared terminology for repo workspace and worktree

Later integration could include:

- deep links from Trellis to Forker views
- Forker action completion events refreshing Trellis workspace state
- a shared local config for repos root and workspace conventions

## Boundary rule

If the user is trying to change Git history or index state, prefer Forker.

If the user is trying to run, inspect, restore, or coordinate live development processes inside a worktree, prefer Trellis.
