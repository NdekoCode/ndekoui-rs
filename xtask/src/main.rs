//! Maintenance tasks of ndekoui-rs, run with `cargo xtask <task>`.

mod hugeicons;
mod sync_icons;
mod sync_theme;
mod upstream;
mod workspace;

use std::env;
use std::process::ExitCode;

const USAGE: &str = "\
Usage:
  cargo xtask sync-theme [--check] [--ndekoui <path>]
  cargo xtask sync-icons --hugeicons <tarball> [--check] [--ndekoui <path>]";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some((task, options)) = arguments.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };

    let outcome = match task.as_str() {
        "sync-theme" => sync_theme::run(options),
        "sync-icons" => sync_icons::run(options),
        _ => Err(format!("Unknown task: {task}\n{USAGE}")),
    };

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
