# Phase 0 implementation inventory

Status: Complete for Phase 0 planning

This inventory identifies the current Herdr surfaces that Trellis implementation phases must preserve or migrate deliberately.

## User-facing Herdr strings and multiplexer concepts

Primary owners:

- `Cargo.toml`: package name, description, homepage/repository metadata, API schema packaging.
- `src/main.rs`: CLI help, config examples, top-level command text.
- `src/cli/`: command implementations and help for workspace, tab, pane, server, agent, status, update, integrations, and completions.
- `src/ui/` and `src/app/input/`: in-app labels, command palette/menu text, onboarding/update overlays, sidebar/navigation copy.
- `docs/next/`, `website/`, `scripts/changelog.py`, `scripts/preview.py`: release docs, release assets, website manifests, generated schema/docs references.
- `src/integration/assets/`: shell integration and agent integration names, comments, and installed helper identifiers.

Concepts to reframe gradually:

- Current `Workspace` means a top-level pane/tab collection. Trellis needs `RepoWorkspace` plus `WorktreeEnvironment` above or beside this legacy runtime workspace.
- Current `Tab` is a layout grouping. Trellis should keep it as a lower-level layout concept inside a worktree environment.
- Current `Pane` remains a runtime resource, not the product's top-level object.
- Current agent status is pane-centered. Trellis should summarize it as worktree environment resource status while keeping detector authority unchanged.

## Persistence, config, socket, and API surfaces

High-risk compatibility surfaces:

- Config path and model: `src/config/io.rs`, `src/config/model.rs`, `src/app/config_io.rs`.
- Session and socket path resolution: `src/session.rs`, `src/server/socket_paths.rs`, `src/api/client.rs`.
- JSON API schema and method names: `src/api/`, `src/app/api/`, `docs/next/api/herdr-api.schema.json`.
- Binary client/server protocol: `src/protocol/wire.rs`, especially `PROTOCOL_VERSION`.
- Server runtime and handoff: `src/server/headless.rs`, `src/server/handoff.rs`, `src/handoff_runtime.rs`, `src/pane.rs`.
- Snapshot capture/restore: `src/persist.rs`, `src/persist/snapshot.rs`, `src/persist/io.rs`.
- Release/update naming: `src/update.rs`, `scripts/changelog.py`, `scripts/preview.py`, release workflow assets.

Phase 0 policy from [ADR 0002](../adr/0002-trellis-compatibility-policy.md): preserve existing Herdr binary, paths, sockets, commands, and API methods while adding Trellis concepts compatibly.

## Current state-owner modules

| Current concern | Current owner modules | Trellis target owner |
|---|---|---|
| App state and pure mutations | `src/app/state.rs`, `src/app/actions.rs`, `src/workspace.rs`, `src/workspace/aggregate.rs` | Keep pure runtime state; add repo/worktree identity as data, not UI state. |
| Workspace/tab/pane model | `src/workspace.rs`, `src/layout.rs`, `src/pane.rs` | Legacy runtime workspace/tab/pane remain lower-level runtime/layout entities. |
| Runtime PTYs | `src/pane.rs`, `src/pty/`, `src/terminal/`, `src/ghostty/` | Preserve as runtime layer under worktree environments. |
| Server runtime/API | `src/server/`, `src/api/`, `src/app/api/` | Expose repo/worktree facts through server/API paths when shared with clients. |
| Client/TUI presentation | `src/client/`, `src/ui/`, `src/app/input/` | Keep launcher, dashboard, switchers, modals, and selection as presentation state. |
| Git status reads | `src/workspace/git/` | Extend into repo/worktree discovery with read-only Git commands. |
| Agent detection | `src/detect/`, `src/detect/manifests/`, `src/api/subscriptions.rs` | Keep detector screen-snapshot based; associate results with worktree ownership outside detection. |
| Config | `src/config/`, `src/app/config_io.rs` | Add repos-root setting through existing Herdr config path. |
| Persistence/restore | `src/persist/`, `src/server/headless.rs` | Add optional repo/worktree identity while restoring legacy unscoped sessions. |

## Migration map

| Current Herdr model | Trellis model | Implementation note |
|---|---|---|
| Herdr installation | Trellis product direction on Herdr-compatible runtime | Keep `herdr` binary and release assets until a separate rename ADR. |
| Workspace | Legacy runtime workspace, or repo workspace depending on API context | Avoid overloading new APIs; use explicit `RepoWorkspace` for discovered repos. |
| Tab | Layout group inside worktree environment | No deep behavior change needed in Phase 1. |
| Pane | Runtime resource inside a worktree environment | Add optional owner identity later; do not change PTY behavior in rename work. |
| Session | Persisted server runtime session | Old sessions restore as unscoped legacy sessions. |
| Workspace Git status by cwd | Worktree Git summary | Extend read-only Git layer; do not infer identity from display labels. |
| Agent pane status | Worktree resource/attention status | Keep screen detection independent from workspace discovery. |
| Socket API | Workspace-aware local runtime API | Add neutral, additive methods; keep current names until explicit deprecation. |

## High-risk surfaces to protect before edits

- Persistence schema and snapshot restore.
- Client/server protocol version and compatibility checks.
- Session identity, session directories, socket override handling, and live handoff.
- Pane/tab/workspace identity invariants and layout restore.
- Agent detection authority and event subscriptions.
- UI input state projection, focus, selection, and command routing.
- Release/update asset names and manifest URLs.

The Phase 0 test baseline names the existing tests that protect these surfaces and the gaps to close before each later phase.
