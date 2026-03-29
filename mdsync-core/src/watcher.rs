//! File watcher using the `notify` crate with debounce.
//!
//! Watches configured directories for markdown file changes,
//! filters by include/exclude globs, and debounces events.

// TODO: Implement in Phase 1
// - create_watcher(config) -> set up notify watcher with debounce
// - filter events against watch[].include and watch[].exclude globs
// - ignore: dotfiles, node_modules/, .mdsync/, .git/
// - symlinks not followed (follow_links = false)
// - if watched directory deleted, log warning; re-check on poll tick
