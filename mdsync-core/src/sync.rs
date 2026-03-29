//! Sync engine — orchestrates local-to-remote and remote-to-local sync.
//!
//! Local→Remote: file change → debounce → hash check → copy to .mdsync/repo/ → git2 stage+commit → git2 push
//! Remote→Local: 5s ref-check → git2 fetch → diff → ff-merge or rebase → copy to project root → update hashes

// TODO: Implement in Phase 1
// - SyncEngine struct holding config, hash store, state, hooks, git repo handle
// - run_sync_loop() -> main select! loop (watcher events + ref-check timer)
// - sync_local_to_remote(changed_files) -> copy, stage, commit, push with rebase retry
// - sync_remote_to_local() -> ref-check, fetch, diff, merge, copy back
// - All git operations serialized through tokio::sync::Mutex
