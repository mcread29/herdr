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

Shows discovered repo workspaces under the configured repos root, defaulting to `~/repos`.

Currently implemented information:

- repo name
- discovered worktree count
- pane count from runtime summaries for open worktrees

Future information, once backed by server-owned data:

- active/recent worktree
- dirty worktree count
- running task count
- last opened time

### Repo workspace dashboard

Shows one repo workspace and all of its discovered Git worktrees.

Currently implemented information and actions:

- worktree list, including nested relative paths and full paths for disambiguation
- branch or detached label when available from discovery
- explicit text labels such as `ACTIVE OPEN`, `OPEN`, and `NOT OPEN`
- pane count and aggregate agent status for open worktrees
- actions to open/switch a worktree and create a shell in a worktree

Future information/actions, once backed by server-owned data or integrations:

- dirty/clean status
- recent/last-opened metadata
- running task state
- direct Forker handoff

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

Currently implemented examples:

- open repo workspace
- switch worktree
- new shell in active worktree

Future examples, once backend concepts or integrations exist:

- attach worktree session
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

Trellis currently remembers:

- layout per worktree through workspace-scoped runtime identity
- agent panes and detached running sessions as panes owned by a workspace/worktree identity when available

Trellis should later remember:

- recent repo workspaces
- active worktree per repo
- named tasks per repo/worktree

Persistence should survive app/client restarts without incorrectly merging state between different worktrees.

## UX principles

- Opening a repo should immediately answer: where am I, what worktrees exist, what is running, and what needs attention?
- Switching worktrees should be as central as switching tabs in an editor.
- Git risk should be visible, but detailed Git workflows should route to Forker unless Trellis has a specific workspace reason to own them.
- Real terminals should feel native and unfaked.
