# Migration from Herdr

Status: Draft

## Summary

The rework from Herdr to Trellis is effectively a new app direction built on useful existing runtime capabilities.

Herdr's core strength is persistent real-terminal multiplexing for agents. Trellis keeps that strength but changes the primary product abstraction from multiplexer sessions to repo/worktree workspaces.

## Concept mapping

| Herdr concept | Trellis direction |
|---|---|
| Workspace | Repo workspace or worktree environment, depending on context |
| Tab | Layout grouping inside a worktree environment |
| Pane | Runtime resource inside a worktree environment |
| Agent status | Workspace resource status |
| Session | Persistent runtime state attached to repo/worktree identity |
| Socket API | Workspace-aware local runtime API |

## Keep

- real terminal panes
- server/client persistence
- detach and reattach
- pane splitting and layout engine
- agent detection foundations
- local-first operation
- terminal-native rendering

## Reframe

- Workspaces become repo/worktree concepts, not arbitrary pane collections.
- Pane management becomes an IDE capability, not the main product story.
- Agent awareness becomes one part of worktree environment state.
- Commands should be named around workspace outcomes.

## Replace or redesign

- onboarding and README positioning
- top-level command structure
- workspace switcher semantics
- persisted identity model
- public docs and terminology
- product website narrative

## Migration risks

- Existing users may expect generic multiplexer behavior.
- Existing persisted sessions may not have repo/worktree identity.
- Existing config names may mention Herdr or multiplexer concepts.
- Socket/API clients may rely on old nouns.

## Migration policy

[ADR 0002: Trellis compatibility policy](../adr/0002-trellis-compatibility-policy.md) decides the Phase 0 migration policy:

1. Trellis is a compatibility-preserving evolution during the initial implementation phases.
2. Existing Herdr config, state, sockets, commands, and API names remain supported.
3. Old sessions restore as legacy/unscoped sessions until repo/worktree identity is added compatibly.
4. Trellis-facing names may be added as aliases or additive APIs after tests cover compatibility.
5. Public package, release asset, and repository renames are deferred to a later explicit ADR.

## Recommended implementation order

The actionable phase plan lives in [Implementation plan](implementation-plan.md).

1. Land docs and ADRs.
2. Use the accepted compatibility policy from ADR 0002.
3. Rename product surfaces with minimal runtime changes.
4. Introduce workspace discovery as additive behavior.
5. Attach runtime sessions to repo/worktree identity.
6. Rework UI around workspace-first flows.
