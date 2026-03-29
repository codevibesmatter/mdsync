//! Conflict detection and stash-based resolution.
//!
//! On rebase failure: abort rebase, stash local version to .mdsync/stash/<timestamp>/,
//! reset to remote, notify user. Interactive resolve via CLI (keep remote / keep mine / manual merge).

// TODO: Implement in Phase 1
// - handle_conflict(repo, files) -> stash local versions, reset to remote, update state
// - create_stash(project_root, files) -> copy conflicting files to .mdsync/stash/<ts>/
// - resolve_keep_remote(conflict) -> discard stash, mark resolved
// - resolve_keep_mine(conflict) -> copy stash back, stage+commit+push, mark resolved
// - resolve_manual(conflict) -> print paths for user, wait for re-run
// - cleanup_old_stashes() -> remove stashes older than 30 days
