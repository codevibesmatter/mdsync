//! Repository initialization — clone, .mdsync/ setup, sync branch creation.

// TODO: Implement in Phase 2 (CLI init command)
// - init(repo_url, project_root) -> clone to .mdsync/repo/, create sync branch, generate config
// - ensure_sync_branch(repo) -> create orphan branch if not exists on remote
// - generate_default_config(project_root) -> scan for docs/, planning/, generate mdsync.yaml
// - setup_gitignore(project_root) -> append .mdsync/ to .gitignore
