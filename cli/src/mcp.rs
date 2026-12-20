//! `cargo ndekoui mcp`: a Model Context Protocol server on stdin and stdout.
//! An AI editor starts it to browse the registry the other commands read,
//! with the tools of ndekoui's hosted server. It never changes a project.

mod catalogue;
mod categories;
mod guidelines;
mod install;
mod item;
mod list;
mod prompts;
mod search;
mod server;
mod setup;
mod theme;

use std::env;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use rmcp::ServiceExt;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::transport::stdio;
use serde::Serialize;
use tokio::runtime::Builder;

use crate::flavour::Flavour;
use crate::project::Project;
use crate::registry::Registry;
use crate::{ProjectOptions, RegistryOptions};
use catalogue::Catalogue;
use server::Server;

/// Set by Claude Code in the environment of each server it starts.
const EDITOR_PROJECT_VARIABLE: &str = "CLAUDE_PROJECT_DIR";

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct McpArgs {
    #[command(subcommand)]
    action: Option<McpAction>,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

#[derive(Subcommand)]
enum McpAction {
    /// Write the setting an editor reads to start this server in the project
    Init(setup::SetupArgs),
}

/// What every tool reads: the registry, and the framework of each call.
pub struct Sources {
    registry: Registry,
    frameworks: Frameworks,
}

/// The framework of a call: the one it names, else `--flavour`, else the one
/// the project's `Cargo.toml` depends on.
struct Frameworks {
    asked: Option<Flavour>,
    /// The project's own framework, or why the project gives none.
    project: Result<Flavour, String>,
}

pub fn run(arguments: &McpArgs) -> Result<(), String> {
    if let Some(McpAction::Init(options)) = &arguments.action {
        return setup::run(options);
    }
    let registry = Registry::open(&arguments.registry.registry)?;
    let frameworks = Frameworks::find(&arguments.project);
    let sources = Sources {
        registry,
        frameworks,
    };
    let server = Server::new(sources);
    let mut builder = Builder::new_current_thread();
    builder.enable_all();
    let runtime = builder
        .build()
        .map_err(|error| format!("Cannot start the MCP server: {error}"))?;
    runtime.block_on(serve(server))
}

/// Answers until the editor closes stdin.
async fn serve(server: Server) -> Result<(), String> {
    let transport = stdio();
    let running = server
        .serve(transport)
        .await
        .map_err(|error| format!("The MCP session did not start: {error}"))?;
    running
        .waiting()
        .await
        .map_err(|error| format!("The MCP server stopped: {error}"))?;
    Ok(())
}

impl Sources {
    fn framework(&self, named: Option<Flavour>) -> Result<Flavour, String> {
        self.frameworks.of_call(named)
    }

    /// The catalogue of the call's framework.
    fn catalogue(&self, named: Option<Flavour>) -> Result<Catalogue, String> {
        let flavour = self.framework(named)?;
        let index = self.registry.index(flavour)?;
        Ok(Catalogue::of(flavour, index))
    }

    /// `cargo ndekoui add` with the items, as the project runs it: it names
    /// the flavour unless the project's `Cargo.toml` gives that one, and the
    /// registry unless it is the public one.
    fn add_command(&self, flavour: Flavour, names: &[&str]) -> String {
        let mut command = String::from("cargo ndekoui add");
        for name in names {
            let word = shell_word(name);
            command.push(' ');
            command.push_str(&word);
        }
        let is_found = self.frameworks.is_project_framework(flavour);
        if !is_found {
            command.push_str(" --flavour ");
            command.push_str(flavour.name());
        }
        if let Some(location) = self.registry.option_value() {
            let word = shell_word(&location);
            command.push_str(" --registry ");
            command.push_str(&word);
        }
        command
    }
}

impl Frameworks {
    fn find(options: &ProjectOptions) -> Self {
        let own = ProjectOptions {
            manifest_path: options.manifest_path.clone(),
            flavour: None,
        };
        let start = editor_project_folder();
        let opened = Project::open_from(&own, start.as_deref());
        let project = opened.map(|project| project.flavour);
        Self {
            asked: options.flavour,
            project,
        }
    }

    fn of_call(&self, named: Option<Flavour>) -> Result<Flavour, String> {
        if let Some(flavour) = named {
            return Ok(flavour);
        }
        if let Some(flavour) = self.asked {
            return Ok(flavour);
        }
        match &self.project {
            Ok(flavour) => Ok(*flavour),
            Err(reason) => Err(format!(
                "Pass framework, leptos or dioxus: the server found no framework of its own. {reason}"
            )),
        }
    }

    /// Whether `add` finds this framework on its own in the project.
    fn is_project_framework(&self, flavour: Flavour) -> bool {
        let Ok(found) = &self.project else {
            return false;
        };
        *found == flavour
    }
}

/// The project folder the editor names, when it names one. Claude Code does,
/// since the folder it starts a server in may be another one.
fn editor_project_folder() -> Option<PathBuf> {
    let value = env::var_os(EDITOR_PROJECT_VARIABLE)?;
    let is_named = !value.is_empty();
    if !is_named {
        return None;
    }
    Some(PathBuf::from(value))
}

/// A word as a POSIX shell reads it back: as it is when it holds only safe
/// characters, else in single quotes. Names and addresses come from the
/// registry, so none may smuggle shell syntax into a command.
fn shell_word(word: &str) -> String {
    let has_characters = !word.is_empty();
    let is_safe = word.chars().all(is_safe_character);
    let is_plain = has_characters && is_safe;
    if is_plain {
        return word.to_string();
    }
    let escaped = word.replace('\'', r"'\''");
    format!("'{escaped}'")
}

fn is_safe_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_mark = matches!(character, '-' | '_' | '.' | '/' | ':');
    is_alphanumeric || is_mark
}

/// Compact JSON, as the hosted server writes its answers.
fn json_text<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| format!("Cannot write the answer: {error}"))
}

/// A tool's answer as one block of JSON.
fn json_answer<T: Serialize>(value: &T) -> Result<CallToolResult, String> {
    let text = json_text(value)?;
    let block = ContentBlock::text(text);
    Ok(CallToolResult::success(vec![block]))
}

/// The hosted server's input schemas bound these numbers, and its SDK refuses
/// a call outside them.
fn check_range(name: &str, value: usize, lowest: usize, highest: usize) -> Result<(), String> {
    let range = lowest..=highest;
    let is_inside = range.contains(&value);
    if is_inside {
        return Ok(());
    }
    Err(format!(
        "{name} must be from {lowest} to {highest}, not {value}."
    ))
}

fn check_length(name: &str, value: &str, lowest: usize, highest: usize) -> Result<(), String> {
    let length = value.chars().count();
    let range = lowest..=highest;
    let is_inside = range.contains(&length);
    if is_inside {
        return Ok(());
    }
    Err(format!(
        "{name} must have from {lowest} to {highest} characters, not {length}."
    ))
}
