use std::path::Path;

pub async fn run(_config_path: Option<&Path>) -> anyhow::Result<()> {
    let mdsync_dir = Path::new(".mdsync");
    let state = mdsync_core::state::MdsyncState::load(mdsync_dir);

    let pending_conflicts = state.conflicts.iter()
        .filter(|c| c.status == mdsync_core::state::ConflictStatus::Pending)
        .count();

    println!("Status:     {:?}", state.status);
    println!(
        "Last sync:  {}",
        state.last_sync.map_or("never".to_string(), |t| t.to_rfc3339())
    );
    println!("Conflicts:  {pending_conflicts}");

    if let Some(err) = &state.last_error {
        println!("Last error: {err}");
    }

    if pending_conflicts > 0 {
        std::process::exit(1);
    }
    Ok(())
}
