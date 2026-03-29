---
initiative: mdsync
type: project
issue_type: feature
status: draft
priority: high
github_issue: null
created: 2026-03-29
updated: 2026-03-29
phases:
  - id: p1
    name: "Core Sync Engine (Rust Library)"
    tasks:
      - "Scaffold Cargo workspace: mdsync-core lib, mdsync-cli bin, mdsync-tray bin"
      - "Implement config parsing (mdsync.yaml) with serde + validation"
      - "Implement content hash store (SHA-256 per file, persisted to .mdsync/hashes.json)"
      - "Implement file watcher using notify crate with debounce (3s)"
      - "Implement git2 operations: staging, committing, branch management, conflict detection"
      - "Implement git2 push and rebase with credential helper auth (HTTPS-first)"
      - "Implement local-to-remote sync flow: watch -> debounce -> hash check -> stage -> commit -> push"
      - "Implement remote-to-local sync flow: poll -> fetch -> diff -> merge/ff-only -> update hashes"
      - "Implement conflict handling: detect rebase failure, stash local version, reset to remote, notify user"
      - "Implement sync lock (serialize all git operations through single async mutex)"
      - "Define extension hook points as trait: PreSync, PostSync, OnConflict, OnInit (no implementation yet)"
      - "Unit tests: config parsing, hash store, conflict branch naming, URL generation"
      - "Unit tests: sync engine with mocked git operations"
  - id: p2
    name: "CLI (mdsync init, watch, status, sync)"
    tasks:
      - "Implement mdsync init <repo-url>: clone repo, create .mdsync/ dir, generate default mdsync.yaml"
      - "Implement mdsync watch: start file watcher + poll loop, run until Ctrl+C"
      - "Implement mdsync status: show sync state, last sync time, pending changes, errors"
      - "Implement mdsync sync: trigger immediate one-shot sync (push + pull)"
      - "Implement mdsync config: print resolved config"
      - "Implement mdsync resolve [branch-name]: mark conflict as resolved, optionally delete remote branch"
      - "Implement mdsync conflicts: list pending conflicts from state.json"
      - "Add clap argument parsing with subcommands"
      - "Add structured logging with tracing crate (file + stderr)"
      - "Unit tests: CLI argument parsing, init flow with temp dirs"
  - id: p3
    name: "Tray UI (Tauri v2)"
    tasks:
      - "Scaffold Tauri v2 app with system tray support"
      - "Implement tray icon with three states: green (synced), yellow (syncing), red (error)"
      - "Implement activity log window: recent syncs, conflicts, errors (last 50 entries)"
      - "Implement quick actions menu: Pause/Resume sync, Trigger sync now, Open config file, Quit"
      - "Wire tray app to mdsync-core library (shared Rust code, no IPC)"
      - "Implement auto-start on login (platform-specific: launchd/systemd/registry)"
      - "Build and test on macOS, Linux, Windows"
  - id: p4
    name: "Conflict UX and Notifications"
    tasks:
      - "Implement system notification on conflict (notify-rust crate)"
      - "Add 'View on GitHub' action button in notification that opens compare URL in browser"
      - "Implement conflict history in tray activity log with resolve action"
      - "Implement tray icon badge/overlay for unresolved conflicts"
      - "Add conflict resolution status tracking (pending/resolved) in .mdsync/state.json"
      - "End-to-end test: simulate rebase conflict, verify branch push and URL generation"
---

# mdsync -- Cross-Platform Markdown Sync Tool

## Overview

`mdsync` is an open-source, cross-platform tool that bidirectionally syncs markdown files between local directories and a dedicated branch in a GitHub repository. It solves the problem that coding agents (Claude Code, Aider, etc.) and developers frequently edit documentation files across multiple machines and worktrees, but no existing tool provides git-backed bidirectional file sync with conflict handling. The current `docs-sync` service in baseplane-infra (`packages/deploy/src/serve/docs-sync.ts`) proves the concept but is tightly coupled to the Baseplane VPS -- mdsync generalizes it into a standalone tool anyone can use.

**Audience:** Developers and AI coding agents who work with markdown documentation across multiple environments.

**Why now:** The docs-sync service works but cannot be used outside the Baseplane server. Multiple teams have expressed interest in syncing docs/planning files across machines. Building this as a standalone open-source tool also decouples baseplane-infra from the sync concern.

---

## Non-Goals

- **Syncing binary files or large assets** -- mdsync handles text files only (`.md`, `.mdx`, `.yaml`). Binary sync is a fundamentally different problem.
- **Replacing git** -- mdsync is not a git client. It uses a single dedicated branch for sync, not the user's working branches.
- **Real-time collaborative editing** -- mdsync syncs on file-save boundaries (debounced), not keystroke-level. It is not Google Docs.
- **GitHub API-based sync** -- all sync uses git protocol (push/pull) via `git2` crate, not the GitHub REST/GraphQL API. No rate limits, no token scoping issues.
- **SSH as default auth** -- mdsync uses HTTPS with the system's git credential helper (supports `gh auth`, OS keychain, PATs). SSH is supported but may not work with complex `~/.ssh/config` setups due to libgit2/libssh2 limitations.
- **MCP server interface** -- the research doc mentions MCP integration. This is deferred to a future spec. The extension hook points are designed to support it later.
- **Plugin/extension runtime in v1** -- hook points are defined as Rust traits in the architecture but not exposed as a loadable plugin system. The first consumer (Baseplane KG integration) will be a separate spec.
- **Monorepo-aware multi-branch sync** -- mdsync syncs to one branch. It does not manage multiple worktrees or branches like the current docs-sync service does.
- **Daemon/service installation in v1** -- `mdsync watch` runs interactively or via the tray app. `mdsync install-service` (systemd/launchd) is deferred to post-v1.
- **Web UI** -- the tray app is the only UI. No web dashboard.

---

## Feature Behaviors

### B1: Configuration Parsing and Validation

**Core:**
- **ID:** config-parse
- **Trigger:** Any mdsync command reads `mdsync.yaml` from the current directory (or `--config <path>`)
- **Expected:** Parse YAML into a strongly-typed `MdsyncConfig` struct. Validate: `remote.repo` is non-empty, `watch` has at least one entry, each `watch[].path` exists on disk, `sync.debounce_ms` is >= 500, `sync.ref_check_interval_s` is >= 2. On validation failure, print specific error and exit with code 1. Missing optional fields use defaults: `remote.branch` = `"mdsync"`, `remote.auth` = `"system"`, `sync.debounce_ms` = `3000`, `sync.ref_check_interval_s` = `5`, `sync.commit_prefix` = `"mdsync:"`.
- **Verify:** Unit test: parse a valid config, assert all fields. Unit test: parse config with missing `remote.repo`, assert error message contains "remote.repo is required". Unit test: parse config with `debounce_ms: 100`, assert error "debounce_ms must be >= 500".
**Source:** `mdsync-core/src/config.rs` (new file)

#### UI Layer
CLI prints validation errors to stderr in red. Tray app shows config error in activity log on startup.

#### API Layer
N/A -- library-level API only.

#### Data Layer
Config file: `mdsync.yaml` in project root.
```yaml
remote:
  repo: owner/repo-name        # or full git URL; HTTPS recommended (https://github.com/owner/repo)
  branch: mdsync                # dedicated sync branch name
  auth: system                  # "system" = use git credential helper (gh auth, OS keychain, PATs)

watch:
  - path: docs/
    include: ["*.md", "*.mdx"]
    exclude: ["_drafts/**"]
  - path: planning/
    include: ["*.md", "*.yaml"]

sync:
  debounce_ms: 3000
  ref_check_interval_s: 5
  commit_prefix: "mdsync:"
```

---

### B2: Repository Initialization

**Core:**
- **ID:** repo-init
- **Trigger:** User runs `mdsync init <repo-url>` in an existing project directory
- **Expected:** mdsync always operates on its own dedicated clone stored in `.mdsync/repo/`. It never touches the user's working branch or repo. The init command creates `.mdsync/` directory, clones the repo into `.mdsync/repo/`, checks out the sync branch there, and creates `hashes.json` (empty) and `state.json` (initial state). The file watcher monitors the user's project root for changes. This means: (1) the user's repo stays on whatever branch they want, (2) `.mdsync/repo/` is a separate git clone used only for sync, (3) file changes are detected in the user's project root then copied to `.mdsync/repo/` for staging/commit/push, (4) remote changes pulled to `.mdsync/repo/` are copied back to the user's project root. Check if the sync branch exists on remote. If not, create it as an orphan branch and push. Generate a default `mdsync.yaml` if one does not exist (prompt-free, uses sensible defaults based on directory contents -- scan for `docs/`, `planning/`, `*.md` directories). Append `.mdsync/` to the project's `.gitignore` if not already listed; if no `.gitignore` exists, create one. Print instructions to stdout: "Config written to mdsync.yaml -- edit watch paths, then run `mdsync watch`."
- **Verify:** Unit test with temp dir: run init, assert `.mdsync/repo/` directory exists and is a git clone, assert `mdsync.yaml` exists, assert remote branch exists (mocked git). Unit test: run init in dir with existing `mdsync.yaml`, assert it is NOT overwritten. Unit test: assert `.mdsync/` is added to `.gitignore`.
**Source:** `mdsync-cli/src/commands/init.rs` (new file), `mdsync-core/src/repo.rs` (new file)

#### UI Layer
CLI output:
```
Cloning owner/repo-name...
Created sync branch 'mdsync' (orphan)
Generated mdsync.yaml with watch paths: docs/, planning/
Ready! Edit mdsync.yaml, then run: mdsync watch
```

#### API Layer
N/A.

#### Data Layer
Creates `.mdsync/` directory:
```
.mdsync/
  repo/              # dedicated git clone for sync operations
  hashes.json        # content hash store
  state.json         # sync state + conflicts
```
- `.mdsync/repo/` -- dedicated git clone checked out on the sync branch
- `.mdsync/hashes.json` -- `{}` (empty hash store)
- `.mdsync/state.json` -- `{ "status": "idle", "last_sync": null, "last_error": null, "conflicts": [] }`

---

### B3: Content Hash Store

**Core:**
- **ID:** content-hash-store
- **Trigger:** Before staging a file for commit (local-to-remote) or after pulling a file (remote-to-local)
- **Expected:** Compute SHA-256 hash of file contents. Compare against stored hash in `.mdsync/hashes.json`. If hash matches, skip the file (prevents sync loops where a pull triggers a watch event which triggers a push). On commit, update the stored hash to the new value. Hash store is keyed by relative file path. Deleted files have their hash entry removed. If `hashes.json` cannot be parsed (invalid JSON, partial write), log a warning, treat all files as changed (full re-sync), and overwrite with a fresh hash store after sync completes. Use atomic writes (write to `.tmp` then rename) to prevent partial-write corruption.
- **Verify:** Unit test: write file, compute hash, store it. Write same content again, assert hash check returns "unchanged". Modify file, assert hash check returns "changed". Delete file, assert hash entry is removed. Unit test: write invalid JSON to `hashes.json`, assert all files treated as changed and hash store is rebuilt.
**Source:** `mdsync-core/src/hashes.rs` (new file)

#### UI Layer
N/A -- internal mechanism.

#### API Layer
N/A.

#### Data Layer
`.mdsync/hashes.json`:
```json
{
  "docs/architecture.md": "a1b2c3d4e5f6...",
  "planning/specs/0001-feature.md": "f6e5d4c3b2a1..."
}
```

---

### B4: File Watching with Debounce

**Core:**
- **ID:** file-watch-debounce
- **Trigger:** `mdsync watch` is running, and a file matching a watch path + include pattern is created, modified, or deleted
- **Expected:** The `notify` crate watcher detects the filesystem event. Events are filtered against the configured `watch[].path` and `watch[].include` glob patterns. Events matching `watch[].exclude` glob patterns are silently ignored. Matching events are collected into a debounce window (`sync.debounce_ms`, default 3s). When the debounce timer fires with no new events, the accumulated file set is passed to the sync engine. Events for files outside watch paths or not matching include globs are silently ignored. The watcher ignores: dotfiles, `node_modules/`, `.mdsync/`, `.git/`. Symlinks are not followed; the watcher is configured with `follow_links(false)` and symlinked files are ignored with a debug-level log. File renames are synced as delete + create; git's rename detection may recognize these in history but mdsync does not explicitly track renames. If a watched directory is removed, log a warning. The poll timer (B6) should re-check watched directory existence on each tick and re-establish watchers for directories that reappear.
- **Verify:** Unit test with temp dir: create a watched file, assert watcher emits event. Create a file outside watch path, assert no event. Modify a watched file three times within 3s, assert sync is called once with one file entry (not three). Unit test: create a file matching an exclude pattern, assert no event.
**Source:** `mdsync-core/src/watcher.rs` (new file)

#### UI Layer
Tray icon transitions from green to yellow while debounce timer is active (indicating pending sync).

#### API Layer
N/A.

#### Data Layer
N/A.

---

### B5: Local-to-Remote Sync

**Core:**
- **ID:** local-to-remote-sync
- **Trigger:** Debounce timer fires with a set of changed files (from B4), OR user runs `mdsync sync`
- **Expected:** For each changed file in the user's project root: read content, compute SHA-256, compare with hash store. Skip unchanged files. For remaining files: copy them to `.mdsync/repo/` (preserving relative paths), then use `git2` to stage (`index.add_path()`) in the `.mdsync/repo/` clone, create a commit with message `"{commit_prefix} sync {n} file(s)"`. Then use `git2::Remote::push()` to push to `origin/<branch>`. If push fails (non-fast-forward), use `git2::Repository::rebase()` to rebase local commits onto remote HEAD, then retry push (up to 3 attempts). If rebase succeeds, update hash store and complete. If rebase fails (true conflict), trigger conflict handling (B7). All git operations are serialized through an async mutex to prevent concurrent git state corruption. Auth uses `git2::Cred::credential_helper()` for HTTPS, falling back to `Cred::ssh_key_from_agent()` for SSH remotes. If push fails for network reasons (not non-fast-forward), log the error, keep the local commit, and retry on the next poll tick. Do not create a conflict branch for network errors. After 3 consecutive network failures, set state to 'error' and trigger the persistent-error notification (B11). On next successful sync, trigger the recovery notification.
- **Verify:** Unit test: mock git2 index operations, assert `add_path` called for changed files only. Unit test: simulate push rejection, assert rebase attempted. Unit test: simulate successful rebase-then-push, assert hash store updated. Unit test: simulate network failure on push, assert commit is kept and retried on next tick. Integration test (manual): edit a file, observe commit + push in git log.
**Source:** `mdsync-core/src/sync.rs` (new file), `mdsync-core/src/git_ops.rs` (new file)

#### UI Layer
Tray icon: yellow during sync, green on success, red on failure. Activity log entry: "Synced 3 file(s) to remote" with timestamp.

#### API Layer
N/A.

#### Data Layer
Hash store updated after successful push. Commit created on sync branch.

---

### B6: Remote-to-Local Sync

**Core:**
- **ID:** remote-to-local-sync
- **Trigger:** Ref-check timer fires (every 5s, lightweight ls-remote), OR user runs `mdsync sync`
- **Expected:** Every 5 seconds, use `git2::Remote::ls()` (equivalent to `git ls-remote`) to check the remote sync branch HEAD SHA — this is a lightweight ref-only check (~100 bytes, no object download). If the remote SHA matches the local HEAD, no-op. If different, perform a full `git2::Remote::fetch()`. If remote is ahead: compute diff of changed files (`git2::Diff`), filter to files matching watch paths. Attempt fast-forward merge via `git2` (`reference.set_target()` + checkout). If fast-forward succeeds, copy changed files from `.mdsync/repo/` back to the user's project root, and update hash store for all changed files (prevents the watcher from re-pushing what was just pulled). If fast-forward is not possible (local has diverged), use `git2::Repository::rebase()` to rebase local onto remote in `.mdsync/repo/`. If rebase fails, trigger conflict handling (B7). If fetch fails because the remote branch does not exist, recreate the orphan branch from local state and push. Log a warning.
- **Verify:** Unit test: mock remote HEAD ahead by one commit with docs file change, assert file is updated locally and hash store updated. Unit test: local and remote both have new commits (diverged), assert rebase attempted. Unit test: remote HEAD same as local, assert no-op. Unit test: simulate remote branch deleted, assert orphan branch recreated.
**Source:** `mdsync-core/src/sync.rs` (same file as B5), `mdsync-core/src/git_ops.rs`

#### UI Layer
Activity log entry: "Pulled 2 file(s) from remote" with timestamp.

#### API Layer
N/A.

#### Data Layer
Hash store updated after successful pull to prevent sync loops.

---

### B7: Conflict Detection and Resolution

**Core:**
- **ID:** conflict-resolution
- **Trigger:** `git2::Repository::rebase()` encounters a conflict during either local-to-remote (B5) or remote-to-local (B6) sync
- **Expected:** Abort the failed rebase via `git2::Rebase::abort()`. For each conflicting file: save the user's local version to `.mdsync/stash/<YYYYMMDD-HHMMSS>/<relative-path>` (preserving directory structure). Reset the local sync branch to match remote via `git2::Reference::set_target()` + checkout. Copy the remote version from `.mdsync/repo/` to the user's project root (so they have the latest remote state). Record the conflict in `.mdsync/state.json` with timestamp, stash path, and affected files. Emit a system notification (B11) showing: "Conflict in `docs/foo.md`. Your version saved to `.mdsync/stash/`. Run `mdsync resolve` to choose how to merge." Update hash store for the remote version (so the watcher doesn't re-trigger). Sync continues operating after conflict -- only the conflicting files are stashed; future syncs proceed normally.
- **Verify:** Unit test: simulate rebase failure, assert local version saved to stash dir. Unit test: assert state.json updated with conflict entry. Unit test: assert remote version is active in project root after conflict. Manual test: create true conflict (edit same line on two machines), verify stash created and notification fires.
**Source:** `mdsync-core/src/conflict.rs` (new file)

#### UI Layer
Tray icon turns red with conflict badge. Activity log shows: "Conflict in docs/architecture.md -- your version stashed. Run `mdsync resolve` to fix." System notification (B11) also fires.

#### API Layer
N/A.

#### Data Layer
Stash directory: `.mdsync/stash/<YYYYMMDD-HHMMSS>/` contains the user's conflicting file versions.

`.mdsync/state.json` conflict entry:
```json
{
  "conflicts": [
    {
      "timestamp": "2026-03-29T14:30:22Z",
      "stash_path": ".mdsync/stash/20260329-143022",
      "status": "pending",
      "files": ["docs/architecture.md"]
    }
  ]
}
```

---

### B8: CLI -- mdsync watch

**Core:**
- **ID:** cli-watch
- **Trigger:** User runs `mdsync watch` in a directory with `mdsync.yaml`
- **Expected:** Parse config (B1). Validate `.mdsync/repo/` state (sync branch exists, clean working tree on sync branch in the dedicated clone). Start file watcher on the user's project root (B4). Start poll timer (B6). Run an initial sync (pull remote changes, then push any local changes). Print status line to stderr: "Watching docs/, planning/ -- syncing to owner/repo@mdsync". On each sync event, print a one-line summary. On Ctrl+C (SIGINT), flush any pending sync, close watcher, exit cleanly. On SIGTERM, same graceful shutdown.
- **Verify:** Manual test: run `mdsync watch`, edit a file in a watched directory, observe sync log line. Kill with Ctrl+C, observe clean shutdown message.
**Source:** `mdsync-cli/src/commands/watch.rs` (new file)

#### UI Layer
```
$ mdsync watch
[mdsync] Watching docs/, planning/ -- syncing to owner/repo@mdsync
[mdsync] Initial sync: pulled 0, pushed 2 file(s)
[mdsync] 14:32:05 synced 1 file(s) to remote
[mdsync] 14:33:01 pulled 3 file(s) from remote
^C
[mdsync] Shutting down...
```

#### API Layer
N/A.

#### Data Layer
N/A.

---

### B9: CLI -- mdsync status

**Core:**
- **ID:** cli-status
- **Trigger:** User runs `mdsync status`
- **Expected:** Read `.mdsync/state.json` and `.mdsync/hashes.json`. Print: sync status (idle/syncing/error), last sync time, number of tracked files, pending changes (files changed since last sync), active conflicts. Exit 0 if healthy, exit 1 if error state.
- **Verify:** Unit test: write known state.json, run status command, assert output contains expected fields. Unit test: state with conflict, assert exit code 1.
**Source:** `mdsync-cli/src/commands/status.rs` (new file)

#### UI Layer
```
$ mdsync status
Status:     idle
Branch:     mdsync
Last sync:  2026-03-29 14:32:05 (2m ago)
Tracked:    47 files
Pending:    0 changes
Conflicts:  0
```

#### API Layer
N/A.

#### Data Layer
Reads `.mdsync/state.json` and `.mdsync/hashes.json`.

---

### B10: CLI -- mdsync sync

**Core:**
- **ID:** cli-sync
- **Trigger:** User runs `mdsync sync`
- **Expected:** Perform a single sync cycle: pull remote changes (B6), then push local changes (B5). Print summary. Exit 0 on success, exit 1 on conflict or error. This is a one-shot command, not a long-running watcher.
- **Verify:** Manual test: make a local change, run `mdsync sync`, verify commit pushed to remote. Pull a remote change, run `mdsync sync`, verify file updated locally.
**Source:** `mdsync-cli/src/commands/sync.rs` (new file)

#### UI Layer
```
$ mdsync sync
[mdsync] Pulling from remote... 1 file(s) updated
[mdsync] Pushing to remote... 2 file(s) synced
[mdsync] Done.
```

#### API Layer
N/A.

#### Data Layer
Same as B5 + B6.

---

### B11: System Notifications

**Core:**
- **ID:** system-notifications
- **Trigger:** Conflict detected (B7), sync error persists for > 3 consecutive attempts, or sync recovers from error
- **Expected:** Use `notify-rust` crate to send a desktop notification. On conflict: title "mdsync: Conflict detected", body "Conflicting changes in {file}. Click to view on GitHub.", action button opens compare URL in browser. On persistent error: title "mdsync: Sync error", body with error message. On recovery: title "mdsync: Sync restored". Notifications respect system Do Not Disturb / Focus mode (handled by OS).
- **Verify:** Manual test on each platform: trigger a conflict, observe system notification appears. Click notification action, verify browser opens compare URL.
**Source:** `mdsync-core/src/notify.rs` (new file)

#### UI Layer
Native OS notification with action button. macOS: Notification Center. Linux: freedesktop notifications (libnotify). Windows: toast notification.

#### API Layer
N/A.

#### Data Layer
N/A.

---

### B12: Tray Icon and Status Indicator

**Core:**
- **ID:** tray-icon-status
- **Trigger:** mdsync tray app is running
- **Expected:** System tray icon reflects current sync state. Green icon: last sync successful, no pending changes. Yellow icon: sync in progress or debounce timer active. Red icon: sync error or unresolved conflict. The sync engine emits state-change events via a `tokio::sync::watch` channel. The tray UI subscribes to this channel and updates the icon within 100ms of state change. File-based state polling (`.mdsync/state.json`) is only used by the separate CLI process (`mdsync status`). Tooltip shows: "mdsync: synced 2m ago" or "mdsync: syncing..." or "mdsync: error -- click for details". On Linux, requires `libappindicator3` or `libayatana-appindicator`. Left-click behavior is platform-dependent; the activity log is also accessible via the right-click context menu ('Show Activity Log' item).
- **Verify:** Manual test: observe green icon at rest. Edit a file, observe yellow during sync, green after. Disconnect network, observe red after failed push.
**Source:** `mdsync-tray/src/tray.rs` (new file)

#### UI Layer
Three icon variants (SVG rendered to platform-appropriate format):
- `assets/icon-green.png` -- healthy
- `assets/icon-yellow.png` -- syncing
- `assets/icon-red.png` -- error/conflict

#### API Layer
N/A.

#### Data Layer
Tray receives state updates via `tokio::sync::watch` channel from the in-process sync engine. `.mdsync/state.json` is written for external consumers (CLI) but not polled by the tray.

---

### B13: Tray Activity Log Window

**Core:**
- **ID:** tray-activity-log
- **Trigger:** User clicks the tray icon (left-click on Linux/Windows, click on macOS)
- **Expected:** Opens a small window (400x500px) showing the last 50 sync events. Each entry shows: timestamp, action (pushed/pulled/conflict/error), file count or error message. Conflict entries have a "View on GitHub" link that opens the compare URL. Window stays open until clicked away or explicitly closed. Window position anchors to the tray icon location.
- **Verify:** Manual test: click tray icon, observe activity log window. Trigger a sync, observe new entry appears in the log. Click "View on GitHub" on a conflict entry, observe browser opens.
**Source:** `mdsync-tray/src/ui/activity_log.rs` (new file), `mdsync-tray/src-tauri/` (Tauri v2 app shell)

#### UI Layer
Tauri v2 webview window. Minimal HTML/CSS (no framework -- plain HTML + Tailwind or inline styles). Entries are a scrollable list with alternating row colors. Conflict rows highlighted in red with link button.

#### API Layer
Tauri IPC commands:
- `get_activity_log() -> Vec<ActivityEntry>` -- returns last 50 entries
- `get_sync_status() -> SyncStatus` -- returns current status for header display
- `trigger_sync()` -- triggers immediate sync
- `toggle_pause()` -- pause/resume sync
- `open_config()` -- opens mdsync.yaml in default editor

#### Data Layer
Activity log stored in memory (ring buffer of 50 entries). Not persisted to disk.

---

### B14: Tray Quick Actions

**Core:**
- **ID:** tray-quick-actions
- **Trigger:** User right-clicks the tray icon (or uses menu on macOS)
- **Expected:** Context menu with items: "Sync Now" (triggers B10), "Pause Sync" / "Resume Sync" (toggles watcher and poll timer), "Open Config" (opens `mdsync.yaml` in system default editor), "Quit" (graceful shutdown). Menu items show current state -- "Pause Sync" when running, "Resume Sync" when paused.
- **Verify:** Manual test: right-click tray, observe menu. Click "Sync Now", observe sync executes. Click "Pause Sync", verify no syncs happen on file change. Click "Resume Sync", verify sync resumes.
**Source:** `mdsync-tray/src/tray.rs` (same file as B12)

#### UI Layer
Native context menu via Tauri v2 `SystemTray::with_menu()`.

#### API Layer
N/A -- Tauri event handlers.

#### Data Layer
N/A.

---

### B15: Extension Hook Points (Design Only)

**Core:**
- **ID:** extension-hooks-design
- **Trigger:** N/A -- this behavior defines the architecture for future extension support, not runtime behavior in v1
- **Expected:** The `mdsync-core` library defines a Rust trait `MdsyncHooks` with the following lifecycle methods. In v1, a default no-op implementation is used. The trait is public so downstream crates can implement it. The sync engine accepts an `Arc<dyn MdsyncHooks>` and calls hooks at the appropriate points. No plugin loading mechanism is implemented -- extensions are compiled in as Rust dependencies.
- **Verify:** Code review: trait exists in `mdsync-core/src/hooks.rs` with all methods defined. Unit test: sync engine calls each hook at the correct point (using a mock implementation that records calls).
**Source:** `mdsync-core/src/hooks.rs` (new file)

#### UI Layer
N/A.

#### API Layer
```rust
#[async_trait]
pub trait MdsyncHooks: Send + Sync {
    /// Called once when mdsync initializes (after config parse, before first sync)
    async fn on_init(&self, config: &MdsyncConfig) -> Result<()> { Ok(()) }

    /// Called before each sync cycle begins (before staging files)
    /// Return Err to abort the sync cycle.
    async fn pre_sync(&self, changed_files: &[PathBuf]) -> Result<()> { Ok(()) }

    /// Called after a successful sync cycle (after push/pull completes)
    async fn post_sync(&self, synced_files: &[SyncedFile], direction: SyncDirection) -> Result<()> { Ok(()) }

    /// Called when a conflict is detected (after conflict branch is pushed)
    async fn on_conflict(&self, conflict: &ConflictInfo) -> Result<()> { Ok(()) }

    /// Called when sync encounters a non-conflict error
    async fn on_error(&self, error: &MdsyncError) -> Result<()> { Ok(()) }
}

pub enum SyncDirection { LocalToRemote, RemoteToLocal }

pub struct SyncedFile {
    pub path: PathBuf,
    pub action: SyncAction,  // Created, Modified, Deleted
    pub hash: String,
}

pub struct ConflictInfo {
    pub branch: String,
    pub compare_url: String,
    pub files: Vec<PathBuf>,
    pub timestamp: DateTime<Utc>,
}
```

#### Data Layer
N/A.

---

### B16: Conflict Resolution Workflow

**Core:**
- **ID:** conflict-resolution-workflow
- **Trigger:** User runs `mdsync resolve` or `mdsync conflicts`
- **Expected:** `mdsync conflicts` lists all pending conflicts from `.mdsync/state.json` with stash path, timestamp, and affected files. `mdsync resolve` presents an interactive menu for each pending conflict, showing the stashed (local) version and the current (remote) version side by side. The user chooses one of: (a) **Keep remote** -- discard stash, keep current file as-is, mark resolved; (b) **Keep mine** -- copy stashed version back to project root, stage + commit + push, mark resolved; (c) **Manual merge** -- open both versions in the user's `$EDITOR` (or print paths so the user can merge manually), then on next `mdsync resolve` re-check if the file has changed and mark resolved. After resolution, the stash entry is cleaned up (stash dir deleted). Maximum 20 pending conflicts; stash entries older than 30 days are auto-cleaned with a warning.
- **Verify:** Unit test: create conflict entries in state.json, run `mdsync conflicts`, assert all listed. Unit test: resolve with "keep remote", assert stash deleted and status resolved. Unit test: resolve with "keep mine", assert stashed file copied back and synced. Unit test: create 21 conflicts, assert oldest is cleaned.
**Source:** `mdsync-cli/src/commands/resolve.rs` (new file), `mdsync-core/src/conflict.rs`

#### UI Layer
```
$ mdsync conflicts
Pending conflicts:
  1. docs/architecture.md (2026-03-29 14:30)
     Your version: .mdsync/stash/20260329-143022/docs/architecture.md
     Current (remote) version: docs/architecture.md

$ mdsync resolve
Resolving: docs/architecture.md

  Your version (stashed):   42 lines, modified 2026-03-29 14:28
  Remote version (current): 45 lines, modified 2026-03-29 14:30

  [1] Keep remote version (discard my changes)
  [2] Keep my version (overwrite remote)
  [3] Manual merge (open both in editor)
  Choice: 3

Opening in editor:
  Local:  .mdsync/stash/20260329-143022/docs/architecture.md
  Remote: docs/architecture.md

After editing, run `mdsync resolve` again to confirm.
```

In the tray UI, conflicts show a "Resolve" button that opens the same interactive flow in a terminal, or shows a minimal resolve dialog with the three options.

#### API Layer
N/A.

#### Data Layer
Updates `conflicts[].status` from `"pending"` to `"resolved"` in `.mdsync/state.json`. Deletes corresponding `.mdsync/stash/<timestamp>/` directory.

---

### B17: CLI -- mdsync config

**Core:**
- **ID:** cli-config
- **Trigger:** User runs `mdsync config`
- **Expected:** Parse the config file (B1) and print the fully resolved configuration to stdout in YAML format, including all default values that were applied. Exit 0 on success, exit 1 if config is invalid.
- **Verify:** Unit test: create a minimal config with defaults omitted, run `mdsync config`, assert output includes resolved default values.
**Source:** `mdsync-cli/src/commands/config.rs` (existing file)

#### UI Layer
```
$ mdsync config
remote:
  repo: owner/repo-name
  branch: mdsync
  auth: system
watch:
  - path: docs/
    include: ["*.md", "*.mdx"]
    exclude: ["_drafts/**"]
  - path: planning/
    include: ["*.md", "*.yaml"]
sync:
  debounce_ms: 3000
  ref_check_interval_s: 5
  commit_prefix: "mdsync:"
```

#### API Layer
N/A.

#### Data Layer
Reads `mdsync.yaml`.

---

## Architecture

### Cargo Workspace Layout

```
mdsync/
  Cargo.toml              # workspace root
  mdsync-core/            # library: sync engine, config, hashes, watcher, git ops, hooks
    Cargo.toml
    src/
      lib.rs
      config.rs            # B1: YAML config parsing
      repo.rs              # B2: repo init, branch management
      hashes.rs            # B3: SHA-256 content hash store
      watcher.rs           # B4: notify-based file watcher
      sync.rs              # B5, B6: local-to-remote + remote-to-local sync
      git_ops.rs           # git2 operations (stage, commit, push, fetch, rebase)
      conflict.rs          # B7: conflict detection, branch creation, URL building
      notify.rs            # B11: system notifications
      hooks.rs             # B15: extension hook trait
      state.rs             # state.json read/write
      error.rs             # error types
  mdsync-cli/             # binary: CLI commands
    Cargo.toml
    src/
      main.rs
      commands/
        init.rs            # B2
        watch.rs           # B8
        status.rs          # B9
        sync.rs            # B10
        config.rs
        resolve.rs         # B16
  mdsync-tray/            # binary: Tauri v2 tray app
    Cargo.toml
    src/
      main.rs
      tray.rs              # B12, B14: tray icon + context menu
      ui/
        activity_log.rs    # B13
    src-tauri/             # Tauri v2 config and webview
    assets/
      icon-green.png
      icon-yellow.png
      icon-red.png
```

### Key Dependencies

| Crate | Purpose | Version |
|-------|---------|---------|
| `git2` | In-process git operations (stage, commit, branch, fetch, diff) | 0.19+ |
| `notify` | Cross-platform file watching (inotify/FSEvents/ReadDirectoryChanges) | 7.0+ |
| `serde` + `serde_yaml` | Config and state serialization | latest |
| `sha2` | SHA-256 content hashing | latest |
| `tokio` | Async runtime (timers, process spawning, mutex) | 1.x |
| `clap` | CLI argument parsing | 4.x |
| `tracing` | Structured logging | latest |
| `notify-rust` | Desktop notifications | latest |
| `tauri` | System tray + webview window (v2) | 2.x |
| `open` | Open URLs in default browser | latest |
| `async-trait` | Async trait support for hooks | latest |
| `glob` | File pattern matching for include filters | latest |

### Git Operations Strategy

All git operations use the `git2` crate in-process. No shell-out to the git CLI.

**Auth model**: HTTPS with `git2::Cred::credential_helper()` which reads the system's configured git credential helper. This supports:
- `gh auth setup-git` (GitHub CLI — zero-config)
- macOS Keychain (`osxkeychain`)
- Windows Credential Manager (`wincred`)
- Linux libsecret/gnome-keyring
- Personal access tokens via `.gitconfig` credential store
- SSH agent via `Cred::ssh_key_from_agent()` as fallback (note: does NOT read `~/.ssh/config`)

| Operation | Method | Notes |
|-----------|--------|-------|
| Stage files | `git2::Index::add_path()` | In-process, fast |
| Commit | `git2::Repository::commit()` | In-process |
| Branch create/checkout | `git2::Repository::branch()` / `set_head()` | In-process |
| Fetch | `git2::Remote::fetch()` | In-process, uses credential helper |
| Push | `git2::Remote::push()` | In-process, uses credential helper |
| Diff (HEAD vs remote) | `git2::Diff` | In-process |
| Fast-forward merge | `git2::Reference::set_target()` + checkout | In-process |
| Rebase | `git2::Repository::rebase()` | In-process, iterate + commit each step |
| Rebase abort (on conflict) | `git2::Rebase::abort()` | In-process recovery |

**Known limitation**: git2's rebase uses cherry-pick strategy only (no `rebase-am`). For mdsync's use case (rebasing 1-2 sync commits onto remote HEAD), this is correct and sufficient. If rebase encounters a true conflict (same lines edited), it aborts and triggers the conflict workflow (B7).

### Sync Loop Pseudocode

```
// Watcher monitors user's project root.
// All git operations happen in .mdsync/repo/ (dedicated clone) via git2.
// Files are copied between project root <-> .mdsync/repo/ as needed.

loop {
    select! {
        // File watcher events (debounced) -- watches user's project root
        changed_files = watcher.recv() => {
            let to_sync = changed_files
                .filter(|f| hash_changed(f))  // B3: skip if hash unchanged
            if !to_sync.is_empty() {
                hooks.pre_sync(&to_sync)?;           // B15
                copy_to_sync_repo(to_sync);           // project root -> .mdsync/repo/
                git2_stage_and_commit(to_sync);       // B5 (in .mdsync/repo/)
                match git2_push() {
                    Ok(_) => {
                        update_hashes(to_sync);       // B3
                        hooks.post_sync(to_sync, LocalToRemote)?;  // B15
                    }
                    Err(NonFastForward) => {
                        match git2_rebase() {         // rebase local onto remote
                            Ok(_) => git2_push()?,
                            Err(Conflict) => handle_conflict()  // B7
                        }
                    }
                    Err(NetworkError) => {
                        log_error(); keep_local_commit(); retry_next_tick();
                    }
                }
            }
        }

        // Ref-check timer (every 5s, lightweight ls-remote)
        _ = ref_check_timer.tick() => {
            if !remote_ref_changed() { continue; }  // ls-remote, ~100 bytes
            git2_fetch();                             // full fetch only when ref changed                             // in .mdsync/repo/
            if remote_ahead() {
                let changed = git2_diff();
                hooks.pre_sync(&changed)?;           // B15
                git2_ff_merge() or git2_rebase();
                copy_from_sync_repo(changed);         // .mdsync/repo/ -> project root
                update_hashes(changed);              // B3
                hooks.post_sync(changed, RemoteToLocal)?;  // B15
            }
        }
    }
}
```

---

## Verification Plan

### Phase 1: Core Sync Engine
1. `cargo test -p mdsync-core` -- all unit tests pass
2. Config parsing: valid YAML parses correctly, invalid YAML produces clear errors
3. Hash store: round-trip write/read, change detection, deletion handling
4. Watcher: events fire for matching files, ignore non-matching files, debounce coalesces
5. Git operations: git2 stage/commit/push/fetch/rebase all work on a temp repo with credential mocking
6. Conflict handling: branch name generated correctly, compare URL correct for SSH and HTTPS remotes
7. Hook trait: mock implementation records all calls at correct lifecycle points

### Phase 2: CLI
1. `mdsync init <url>` in a temp directory creates `.mdsync/` and `mdsync.yaml`
2. `mdsync watch` starts and responds to file changes (manual test with temp repo)
3. `mdsync status` shows correct state from `.mdsync/state.json`
4. `mdsync sync` performs one-shot push+pull
5. `mdsync --help` and `mdsync <cmd> --help` produce correct usage text

### Phase 3: Tray UI
1. App launches with system tray icon on macOS, Linux, Windows
2. Tray icon color reflects sync state (green/yellow/red)
3. Left-click opens activity log window with recent sync entries
4. Right-click opens context menu with Sync Now, Pause/Resume, Open Config, Quit
5. "Sync Now" triggers a sync cycle
6. "Pause/Resume" toggles watcher and poll timer

### Phase 4: Conflict UX
1. Force a true conflict (edit same file on two machines simultaneously)
2. System notification appears with conflict details
3. Local version saved to `.mdsync/stash/` with correct directory structure
4. Remote version is active in user's project root
5. Tray icon shows red with conflict indicator
6. `mdsync conflicts` lists the pending conflict with both file paths
7. `mdsync resolve` presents interactive menu (keep remote / keep mine / manual merge)
8. After resolution, stash is cleaned up and sync resumes normally
9. After conflict, future syncs continue operating (only conflicting files are stashed)
