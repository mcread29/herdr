# Design system

Status: Draft

## Product feel

Trellis should feel like a focused terminal IDE: dense, durable, calm, and workspace-aware. It should inherit Herdr's terminal-native strengths while shifting the surrounding product language toward repo/worktree environments.

## Visual principles

- Workspace identity should always be visible.
- Active worktree should be unmistakable.
- Running processes and blocked agents should be visible without overwhelming the terminal.
- Avoid decorative UI that competes with terminal content.
- Favor editor/debugger/workbench patterns over dashboards.

## Information hierarchy

1. Repo workspace
2. Active worktree
3. Running environment state
4. Pane/task/agent details
5. Low-level terminal controls

## Core surfaces

- Workspace launcher
- Repo workspace dashboard
- Worktree switcher
- Terminal layout area
- Task/agent/status side panel
- Command palette
- Status bar

## State encoding

Use color with text/icon labels. Do not rely on color alone.

Suggested semantic states:

- Clean: neutral or green with `clean` label.
- Dirty: amber with changed count.
- Risk/destructive: red with explicit copy.
- Running: blue or animated textual marker when motion is allowed.
- Blocked agent: red or amber plus `blocked` label.
- Done agent: blue/green plus `done` label.

## Interaction principles

- Switching worktrees should be fast and central.
- Pane operations should remain available but secondary.
- Commands should name workspace outcomes, for example `new shell in worktree`, not only `split pane`.
- Destructive actions require explicit confirmation.
- Keyboard and mouse should both be first-class.

## Tone

Use precise, local-first language. Avoid generic AI-dashboard wording. Trellis is a professional workbench for local development environments.
