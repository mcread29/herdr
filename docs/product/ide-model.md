# IDE model

Status: Draft

## Direction

Trellis should feel like a terminal-native IDE for a repo workspace, not a generic multiplexer.

The main hierarchy is:

```text
Repos root
  Repo workspace
    Worktree environment
      Layout
        Panes
        Tasks
        Agents
        Logs
```

Panes are important, but they are no longer the product's top-level concept.

## Primary surfaces

### Workspace launcher

Shows discovered repo workspaces under `~/repos` and their high-level state.

Useful information:

- repo name
- active/recent worktree
- dirty worktree count
- running task/agent count
- last opened time

### Repo workspace dashboard

Shows one repo workspace and all of its worktrees.

Useful information:

- worktree list
- active branch/HEAD
- dirty/clean status
- running sessions per worktree
- quick actions for open, attach, create shell, and open in Forker

### Worktree environment

The main daily work surface. It restores a layout for one worktree and contains real terminal panes.

Common panes:

- shell
- editor
- test runner
- dev server
- logs
- coding agent

### Command palette

A workspace-aware command surface. Commands should be phrased around repo/worktree actions, not generic pane manipulation first.

Examples:

- open repo workspace
- switch worktree
- attach worktree session
- new shell in active worktree
- run test task
- open in Forker
- show dirty worktrees

## Terminal multiplexing role

Trellis keeps the useful Herdr runtime capabilities:

- real PTYs
- pane splitting
- detach/reattach
- persistent server
- remote attachment where applicable
- agent state detection
- local socket/API potential

But these capabilities support the workspace IDE. They should be introduced in the UI as workspace resources rather than as the whole product.

## State model

Trellis should distinguish:

- **Workspace facts:** repo path, worktree path, branch, HEAD, git status summary.
- **Runtime facts:** running PTYs, process IDs, task state, agent state.
- **Presentation state:** selected item, focused pane, layout, filters, expanded groups.
- **User preferences:** repos root, default panes, task presets, theme, keybindings.

## Persistence goals

Trellis should remember:

- recent repo workspaces
- active worktree per repo
- layout per worktree
- named tasks per repo/worktree
- agent panes per worktree
- detached running sessions

Persistence should survive app/client restarts without incorrectly merging state between different worktrees.

## UX principles

- Opening a repo should immediately answer: where am I, what worktrees exist, what is running, and what needs attention?
- Switching worktrees should be as central as switching tabs in an editor.
- Git risk should be visible, but detailed Git workflows should route to Forker unless Trellis has a specific workspace reason to own them.
- Real terminals should feel native and unfaked.
