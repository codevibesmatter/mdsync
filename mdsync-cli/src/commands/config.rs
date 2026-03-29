use std::path::Path;

pub async fn run(config_path: Option<&Path>) -> anyhow::Result<()> {
    let config_path = config_path.unwrap_or(Path::new("mdsync.yaml"));
    let config = mdsync_core::config::MdsyncConfig::load(config_path)?;
    let yaml = serde_yaml::to_string(&config)?;
    println!("{yaml}");
    Ok(())
}
