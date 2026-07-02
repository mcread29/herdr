# Phase 0 test baseline

Status: Complete for Phase 0 planning

This baseline names the tests and validation commands that protect existing Herdr behavior before Trellis implementation begins.

## Required validation before Phase 1 edits

Run:

```bash
just check
```

Current Phase 0 validation was run on 2026-07-02 with the canonical command:

```bash
just check
```

Result: passed. The run included formatting, clippy, cargo-nextest, plugin marketplace tests, Windows-target clippy, and maintenance Python tests.

## Characterization tests to preserve

These existing tests are the baseline for broad Trellis refactors:

| Risk surface | Baseline coverage |
|---|---|
| App/workspace identity and layout invariants | Unit tests under `src/workspace/aggregate.rs`, `src/app/api/layouts.rs`, `src/app/input/sidebar.rs`, `src/app/input/navigate.rs`; use `AppState::assert_invariants_for_test()` where identity/layout changes are involved. |
| Snapshot capture/restore and old snapshot compatibility | `src/persist/snapshot.rs`, including restore fallback, historical JSON parsing, pane labels/cwd, sidebar fields, and persisted agent session capture. |
| Config paths and config model | `src/config/io.rs`, `src/config/model.rs`, `src/app/config_io.rs`, plus command tests that exercise default config output and reload/reset behavior. |
| Session names, data directories, and socket paths | `src/session.rs`, `src/server/socket_paths.rs`, `src/api/client.rs`, and server autodetection tests in `src/server/autodetect.rs`. |
| Binary client/server protocol compatibility | `src/protocol/wire.rs`, `src/server/client_transport.rs`, and API session status tests in `src/app/api/session.rs`. |
| JSON API method behavior | Tests under `src/app/api/` and API schema generation/fixtures under `docs/next/api/`. |
| Handoff/live runtime preservation | `src/server/handoff.rs`, `src/server/headless.rs`, `src/handoff_runtime.rs`, `src/pane.rs`, plus `scripts/smoke_live_handoff_sessions.sh` for live smoke validation when handoff/session code changes. |
| Pane runtime and PTY behavior | `src/pane.rs`, `src/pty/`, `src/terminal/`, `src/ghostty/`, and layout/render-adjacent tests that avoid requiring real PTYs where possible. |
| Git read behavior | `src/workspace/git/discovery.rs`, `src/workspace/git/status.rs`, and `src/workspace/git/config.rs`. |
| Agent detection authority | `src/detect/`, `src/detect/manifest.rs`, `src/detect/manifest/tests.rs`, and maintenance manifest checks in `just test`. |
| CLI and completion compatibility | `src/cli/`, `src/cli/api.rs`, `src/cli/completion.rs`. |
| Release/update naming | `src/update.rs`, `scripts/test_changelog.py`, `scripts/test_preview.py`. |

## Intentional gaps and closing phases

| Gap | Close in phase |
|---|---|
| Trellis command aliases need ongoing coverage as the alias set grows. | Phase 1.2 completed initial dispatch and completion-spec tests for `open`, `shell`, `workspace open`, and `worktree switch`; future aliases should add matching tests. |
| Repo workspace discovery is only partially represented by current Git status/discovery helpers. | Phase 2.2 and 2.3: add fixture-based discovery and porcelain parser tests. |
| Optional repo/worktree identity is not yet present in persisted sessions. | Phase 3.1: add old-snapshot restore tests plus adversarial identity invariant tests. |
| Per-worktree layout persistence does not exist. | Phase 3.3: add multi-worktree restore tests with same branch names in different repos. |
| Worktree-aware agent/task association does not exist. | Phase 3.4: add ownership tests while keeping detection tests screen-snapshot based. |
| Forker handoff behavior does not exist. | Phase 5.1 and 5.3: add availability/failure/config tests without requiring Forker for baseline operation. |

## Baseline rule for later implementation

Before moving or renaming code across two or more high-risk surfaces, add or identify a characterization test first. Identity/state refactors should use the project's test-only invariant helpers and adversarial identity fixtures when available.
