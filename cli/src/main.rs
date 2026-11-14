//! `cargo ndekoui` copies ndekoui items into a Leptos or Dioxus project, the
//! shadcn way: each item's files come from a registry and become the
//! project's own code.

mod add;
mod crates;
mod flavour;
mod init;
mod install;
mod list;
mod mcp;
mod modules;
mod project;
mod registry;
mod report;
mod tailwind;

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

use crate::flavour::Flavour;

/// Cargo runs `cargo-ndekoui ndekoui <arguments>` for `cargo ndekoui <arguments>`.
const SUBCOMMAND: &str = "ndekoui";

#[derive(Parser)]
#[command(name = "cargo ndekoui", bin_name = "cargo ndekoui", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Copy items, and the items they need, into the project
    Add(add::AddArgs),
    /// Set the project up: lay the theme down beside its Tailwind input
    Init(init::InitArgs),
    /// List the items of the registry, with their titles
    List(list::ListArgs),
    /// Serve the registry to AI editors over MCP, on stdin and stdout
    Mcp(mcp::McpArgs),
}

#[derive(Args)]
pub struct RegistryOptions {
    /// Registry to read: its address, or a folder with one folder per flavour (`dist/r/rs` in ndekoui-rs)
    #[arg(long, value_name = "ADDRESS|PATH", default_value = registry::PUBLIC_ADDRESS)]
    pub registry: String,
}

#[derive(Args)]
pub struct StyleOptions {
    /// Tailwind input, from the project folder [default: the one the project's build tool reads]
    #[arg(long, value_name = "PATH")]
    pub tailwind_input: Option<String>,
}

#[derive(Args)]
pub struct ProjectOptions {
    /// Cargo.toml of the project [default: the nearest one, from the current folder up]
    #[arg(long, value_name = "PATH")]
    pub manifest_path: Option<PathBuf>,

    /// Flavour of the items [default: the framework the project's Cargo.toml depends on]
    #[arg(long, value_enum)]
    pub flavour: Option<Flavour>,
}

fn main() -> ExitCode {
    let arguments = command_line();
    let cli = Cli::parse_from(arguments);
    let outcome = match cli.command {
        Command::Add(options) => add::run(&options),
        Command::Init(options) => init::run(&options),
        Command::List(options) => list::run(&options),
        Command::Mcp(options) => mcp::run(&options),
    };
    let Err(message) = outcome else {
        return ExitCode::SUCCESS;
    };
    eprintln!("error: {message}");
    ExitCode::FAILURE
}

/// The arguments without the word Cargo adds, so the binary also runs on its own.
fn command_line() -> Vec<OsString> {
    let mut arguments: Vec<OsString> = env::args_os().collect();
    let called_by_cargo = arguments
        .get(1)
        .is_some_and(|argument| argument == SUBCOMMAND);
    if called_by_cargo {
        arguments.remove(1);
    }
    arguments
}

/// `1 file`, `2 files`.
pub fn counted(count: usize, one: &str, many: &str) -> String {
    let is_one = count == 1;
    let mut noun = many;
    if is_one {
        noun = one;
    }
    format!("{count} {noun}")
}
