# 0002: Trellis compatibility policy

Status: Accepted

## Context

The Trellis rework changes Herdr from a multiplexer-first product into a workspace-first terminal IDE. That product shift should not break the existing persistent terminal runtime, installed command names, local automation, or saved sessions while the new model is introduced.

Phase 0 needs one policy that later implementation phases can reference instead of reopening compatibility questions during each rename or model change.

## Decision

Trellis will be a **compatibility-preserving evolution** of Herdr during the initial implementation phases.

The public product direction and planning docs may use the Trellis name, but runtime compatibility remains anchored on existing Herdr names until a later explicit release/migration decision changes them.

## Compatibility rules

| Surface | Phase 0 policy |
|---|---|
| Binary name | Keep `herdr` as the supported binary. A future `trellis` binary or alias may be added, but existing `herdr` invocations must keep working. |
| Package/repository names | Keep package and repository names as Herdr for now. Do not rename release assets, Homebrew/Nix package names, or GitHub repository paths in the initial Trellis work. |
| Config path | Keep the existing Herdr config path, including debug-path behavior such as `herdr-dev`. Do not auto-move config to a Trellis directory in early phases. |
| State/persistence path | Keep existing Herdr state and snapshot locations. New Trellis workspace metadata may be added compatibly, but old snapshots must remain readable. |
| Socket path | Keep `herdr.sock` and `herdr-client.sock` paths and the existing session subdirectory layout. Environment overrides keep their current names. |
| API and protocol naming | Keep existing JSON API methods and binary protocol messages working. New workspace-aware APIs should use neutral runtime/domain names and be additive unless a protocol bump and migration note explicitly say otherwise. |
| Session migration | Existing sessions load as legacy/unscoped runtime sessions. Repo/worktree identity is added optionally and must not be required to restore old sessions. |
| Command names | Existing CLI commands remain supported. Trellis-facing command names may be introduced as aliases or new additive commands after tests cover alias behavior. |
| User-visible product copy | New planning and unreleased docs may prefer Trellis language. Runtime copy can shift gradually only where it does not imply unsupported command/path renames. |

## User-visible breaking changes

None are planned for Phase 1 or Phase 2. Any later breaking rename of binaries, packages, paths, sockets, or API names requires a separate accepted ADR and migration plan.

## Consequences

- Implementation can start by adding Trellis concepts without a hard cutover.
- Existing users keep their installed binary, config, sockets, sessions, scripts, and API clients.
- New persisted fields must be optional or have defaults so old snapshots remain readable.
- Tests for command aliases, snapshot compatibility, session restore, and protocol compatibility are required before changing those surfaces.
- Planning docs should distinguish Trellis product direction from currently supported Herdr runtime names.

## Follow-up decisions

A later ADR may decide when or whether to:

- ship a `trellis` binary;
- move config/state paths;
- rename release assets or repository/package names;
- deprecate Herdr command names;
- expose a fully Trellis-branded public API.
