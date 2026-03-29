use std::path::Path;

pub async fn run() -> anyhow::Result<()> {
    let mdsync_dir = Path::new(".mdsync");
    let state = mdsync_core::state::MdsyncState::load(mdsync_dir);

    let pending: Vec<_> = state.conflicts.iter()
        .filter(|c| c.status == mdsync_core::state::ConflictStatus::Pending)
        .collect();

    if pending.is_empty() {
        println!("No pending conflicts.");
        return Ok(());
    }

    println!("Pending conflicts:");
    for (i, conflict) in pending.iter().enumerate() {
        println!(
            "  {}. {} ({})",
            i + 1,
            conflict.stash_path.display(),
            conflict.timestamp.format("%Y-%m-%d %H:%M"),
        );
        for file in &conflict.files {
            println!("     File: {}", file.display());
        }
    }
    Ok(())
}
