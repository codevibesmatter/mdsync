pub async fn run(repo_url: &str) -> anyhow::Result<()> {
    tracing::info!("Initializing mdsync with repo: {repo_url}");
    // TODO: Phase 2 — clone repo to .mdsync/repo/, create sync branch, generate config
    eprintln!("[mdsync] init not yet implemented");
    Ok(())
}
