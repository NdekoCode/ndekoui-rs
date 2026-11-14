//! `cargo ndekoui mcp`: a Model Context Protocol server on stdin and stdout.
//! An AI editor starts it to browse the registry the other commands read,
//! with the tools of ndekoui's hosted server. It never changes a project.

mod catalogue;
mod list;
mod search;
mod server;

use clap::Args;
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

#[derive(Args)]
pub struct McpArgs {
    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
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
    /// The catalogue of the call's framework.
    fn catalogue(&self, named: Option<Flavour>) -> Result<Catalogue, String> {
        let flavour = self.frameworks.of_call(named)?;
        let index = self.registry.index(flavour)?;
        Ok(Catalogue::of(flavour, index))
    }
}

impl Frameworks {
    fn find(options: &ProjectOptions) -> Self {
        let own = ProjectOptions {
            manifest_path: options.manifest_path.clone(),
            flavour: None,
        };
        let opened = Project::open(&own);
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
}

/// A tool's answer as one block of compact JSON, as the hosted server writes it.
fn json_answer<T: Serialize>(value: &T) -> Result<CallToolResult, String> {
    let text = serde_json::to_string(value)
        .map_err(|error| format!("Cannot write the answer: {error}"))?;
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
