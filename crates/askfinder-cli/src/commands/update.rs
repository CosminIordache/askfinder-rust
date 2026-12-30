use anyhow::{Context, Result, bail};
use axoupdater::AxoUpdater;

/// Updates askf to the latest version published on GitHub.
pub fn run() -> Result<()> {
    let current = env!("CARGO_PKG_VERSION");
    let mut updater = AxoUpdater::new_for("askfinder-cli");

    updater
        .load_receipt()
        .context("askf was not installed with the install script, so it cannot update itself")?;

    if !updater.check_receipt_is_for_this_executable()? {
        bail!("This askf was not installed with the install script, so it cannot update itself");
    }

    updater.set_current_version(current.parse()?)?;
    updater.disable_installer_output();

    println!("Checking for updates...");

    match updater.run_sync().context("Could not update askf")? {
        Some(result) => {
            println!("Updated: {current} -> {}", result.new_version);
            println!("If you use the skill, refresh it with: askf skill claude (or opencode)");
        }
        None => println!("askf is already up to date ({current})"),
    }
    Ok(())
}
