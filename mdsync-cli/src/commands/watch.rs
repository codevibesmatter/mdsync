use std::path::Path;

pub async fn run(config_path: Option<&Path>) -> anyhow::Result<()> {
    let config_path = config_path.unwrap_or(Path::new("mdsync.yaml"));
    let config = mdsync_core::config::MdsyncConfig::load(config_path)?;

    let watch_paths: Vec<_> = config.watch.iter().map(|w| w.path.display().to_string()).collect();
    eprintln!(
        "[mdsync] Watching {} -- syncing to {}@{}",
        watch_paths.join(", "),
        config.remote.repo,
        config.remote.branch,
    );

    // TODO: Phase 2 — start watcher + ref-check loop, run until Ctrl+C
    eprintln!("[mdsync] watch not yet implemented");
    Ok(())
}
