use std::path::Path;

pub async fn run(config_path: Option<&Path>) -> anyhow::Result<()> {
    let config_path = config_path.unwrap_or(Path::new("mdsync.yaml"));
    let _config = mdsync_core::config::MdsyncConfig::load(config_path)?;
    // TODO: Phase 2 — one-shot pull + push
    eprintln!("[mdsync] sync not yet implemented");
    Ok(())
}
