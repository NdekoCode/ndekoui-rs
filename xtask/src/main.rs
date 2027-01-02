mod build_registry;
mod build_site;
mod file_history;
mod hugeicons;
mod literal;
mod npm;
mod rust_theme;
mod site_pages;
mod sync_icons;
mod sync_merge;
mod sync_templates;
mod sync_theme;
mod upstream;
mod workspace;

use std::env;
use std::process::ExitCode;

const USAGE: &str = "\
Usage:
  cargo xtask sync-theme [--check] [--ndekoui <path>]
  cargo xtask sync-templates [--check]
  cargo xtask sync-icons --hugeicons <tarball> [--check] [--ndekoui <path>]
  cargo xtask sync-merge --tailwind-merge <tarball> [--check] [--ndekoui <path>]
  cargo xtask build-registry [--check] [--ndekoui <path>]
  cargo xtask file-history [--check]
  cargo xtask build-site --leptos <built gallery> --dioxus <built gallery> --gpui <built pages> --out <new folder>";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let Some((task, options)) = arguments.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };

    let outcome = match task.as_str() {
        "sync-theme" => sync_theme::run(options),
        "sync-templates" => sync_templates::run(options),
        "sync-icons" => sync_icons::run(options),
        "sync-merge" => sync_merge::run(options),
        "build-registry" => build_registry::run(options),
        "file-history" => file_history::run(options),
        "build-site" => build_site::run(options),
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
