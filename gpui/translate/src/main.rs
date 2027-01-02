//! Turns the Dioxus items of the registry into GPUI ones.
//!
//! `items [--only <path prefix>] [--why] [--write]` translates, `coverage` lists the classes not known.

mod classes;
mod rsx;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "items [--only <path prefix>] [--why] [--write] | coverage";

fn options_of(arguments: &[String]) -> Result<rsx::Options, String> {
    let mut options = rsx::Options::default();
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--write" => options.writes = true,
            "--why" => options.explains = true,
            "--only" => {
                let start = arguments.next();
                let start = start.ok_or("--only takes a path prefix")?;
                options.only.push(start.clone());
            }
            other => return Err(format!("{other}? {USAGE}")),
        }
    }
    Ok(options)
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = arguments.split_first() else {
        return Err(USAGE.to_string());
    };
    match command.as_str() {
        "items" => rsx::run(&root, &options_of(rest)?),
        "coverage" => {
            println!("{}", classes::coverage(&root));
            Ok(())
        }
        other => Err(format!("{other}? {USAGE}")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
