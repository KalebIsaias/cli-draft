use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use std::borrow::Cow;
use std::time::Duration;

pub fn run<'a>(no_color: bool, path: Cow<'a, str>) -> Result<()> {
    // Logs and spinners to STDERR via indicatif
    let pb = ProgressBar::new_spinner();

    let template = if no_color {
        "[{elapsed_precise}] {msg}"
    } else {
        "{spinner:.green} [{elapsed_precise}] {msg}"
    };

    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template(template)?,
    );
    pb.set_message(format!("Initializing cheguers DB at '{}'...", path));
    pb.enable_steady_tick(Duration::from_millis(100));

    // Simulate work
    std::thread::sleep(Duration::from_secs(1));

    pb.finish_with_message("Initialization complete.");
    Ok(())
}
