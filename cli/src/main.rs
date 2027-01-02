mod add;
mod ask;
mod build;
mod check;
mod connect;
mod crates;
mod create;
mod diff;
mod directory;
mod docs;
mod flavour;
mod github;
mod gpui;
mod info;
mod init;
mod install;
mod installed;
mod launcher;
mod list;
mod mcp;
mod modules;
mod project;
mod registries;
mod registry;
mod report;
mod search;
mod settings;
mod source;
mod tailwind;
mod templates;
mod update;
mod view;
mod writes;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

use crate::flavour::Flavour;

#[derive(Parser)]
#[command(name = "ndekoui", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Copy items, and the items they need, into the project
    Add(add::AddArgs),
    /// Bring the items you have to the latest version, and keep what you changed
    #[command(visible_alias = "upgrade")]
    Update(update::UpdateArgs),
    /// Make a new project, or set up the one in this folder
    Init(init::InitArgs),
    /// Show the framework, the versions and the items of the project
    Info(info::InfoArgs),
    /// List the items of the registry, with their titles
    List(list::ListArgs),
    /// Find items by what they do
    Search(search::SearchArgs),
    /// Show the source of an item, with what it needs, before adding it
    View(view::ViewArgs),
    /// Build a registry of your own from a registry.json
    Build(build::BuildArgs),
    /// Check that every item of a registry can be installed
    Check(check::CheckArgs),
    /// Give the address of an item's page, or of the guides
    Docs(docs::DocsArgs),
    /// Serve the registry to AI editors over MCP, on stdin and stdout
    Mcp(mcp::McpArgs),
}

#[derive(Args)]
pub struct RegistryOptions {
    /// Registry to read: its address, a folder with one folder per flavour, a name such as @acme, from Cargo.toml or ndekoui's directory, or github:owner/repository
    #[arg(long, value_name = "ADDRESS|PATH|NAME", default_value = registry::PUBLIC_ADDRESS)]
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
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Add(options) => add::run(&options),
        Command::Build(options) => build::run(&options),
        Command::Check(options) => check::run(&options),
        Command::Docs(options) => docs::run(&options),
        Command::Info(options) => info::run(&options),
        Command::Init(options) => init::run(&options),
        Command::List(options) => list::run(&options),
        Command::Mcp(options) => mcp::run(&options),
        Command::Search(options) => search::run(&options),
        Command::Update(options) => update::run(&options),
        Command::View(options) => view::run(&options),
    };
    let Err(message) = outcome else {
        return ExitCode::SUCCESS;
    };
    eprintln!("error: {message}");
    ExitCode::FAILURE
}

pub fn counted(count: usize, one: &str, many: &str) -> String {
    let is_one = count == 1;
    let mut noun = many;
    if is_one {
        noun = one;
    }
    format!("{count} {noun}")
}
