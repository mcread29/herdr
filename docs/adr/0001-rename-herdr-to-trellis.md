# 0001: Rename Herdr to Trellis

Status: Accepted

## Context

Herdr currently presents itself as a terminal multiplexer and agent runtime. The planned rework changes the product into a workspace-first terminal IDE for the local `~/repos/*` bare-repository and git-worktree model.

This is a large enough product shift that the old name and positioning no longer fit well.

## Decision

Rename the app direction to **Trellis**.

Trellis will be documented as an opinionated workspace manager / terminal IDE built around repo workspaces and worktree environments.

## Rationale

The name Trellis fits the new model:

- branches are supported and organized
- multiple workstreams grow from one repo root
- each worktree has a stable place
- the structure matters as much as the live processes inside it

## Consequences

- Public product docs should use Trellis for the new direction.
- Existing Herdr implementation details can remain until code migration begins.
- Compatibility is governed by [ADR 0002](0002-trellis-compatibility-policy.md): early Trellis work preserves existing Herdr binaries, paths, sockets, commands, APIs, and sessions.
- User-facing messaging should shift from multiplexer-first to workspace-first.

## Follow-up questions

These are deferred by [ADR 0002](0002-trellis-compatibility-policy.md) and require separate decisions before implementation:

- When should a `trellis` binary or alias ship?
- When, if ever, should config/state paths move from Herdr paths to Trellis paths?
- When should Herdr-branded command names be deprecated?
- Should the GitHub repository name change after the first working Trellis build?
