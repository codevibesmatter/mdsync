//! Git operations via git2 — stage, commit, push, fetch, rebase, conflict detection.
//!
//! All operations use the git2 crate in-process. Auth uses credential_helper
//! for HTTPS (supports gh auth, OS keychains, PATs) with ssh_key_from_agent fallback.

use git2::{Cred, FetchOptions, RemoteCallbacks, Repository};
use std::path::Path;

/// Build remote callbacks with credential helper auth.
pub fn build_callbacks() -> RemoteCallbacks<'static> {
    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(|_url, username_from_url, allowed_types| {
        // Try credential helper first (HTTPS)
        if allowed_types.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
            if let Ok(cred) = Cred::credential_helper(
                &git2::Config::open_default()?,
                _url,
                username_from_url,
            ) {
                return Ok(cred);
            }
        }
        // Fallback to SSH agent
        if allowed_types.contains(git2::CredentialType::SSH_KEY) {
            let username = username_from_url.unwrap_or("git");
            return Cred::ssh_key_from_agent(username);
        }
        Err(git2::Error::from_str("no suitable credentials found"))
    });
    callbacks
}

/// Build fetch options with auth callbacks.
pub fn build_fetch_options() -> FetchOptions<'static> {
    let mut opts = FetchOptions::new();
    opts.remote_callbacks(build_callbacks());
    opts
}

/// Open a git2 Repository at the given path.
pub fn open_repo(path: &Path) -> anyhow::Result<Repository> {
    Ok(Repository::open(path)?)
}

// TODO: Implement in Phase 1
// - stage_files(repo, files) -> stage files via index.add_path()
// - commit(repo, message) -> create commit
// - push(repo, branch) -> push via Remote::push() with auth callbacks
// - fetch(repo, branch) -> fetch via Remote::fetch() with auth callbacks
// - check_remote_ref(repo, branch) -> lightweight ls-remote ref check
// - rebase(repo) -> rebase local onto remote HEAD
// - detect_conflicts(repo) -> check index.has_conflicts()
// - create_branch(repo, name, target) -> create branch at commit
// - ff_merge(repo, target) -> fast-forward via reference.set_target()
