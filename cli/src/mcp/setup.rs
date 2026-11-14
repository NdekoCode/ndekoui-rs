//! `cargo ndekoui mcp init`: writes the setting an editor reads to start
//! `cargo ndekoui mcp` in the project, beside the project's other servers.

mod codex;

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use clap::{Args, ValueEnum};
use serde::Serialize;
use serde_json::ser::PrettyFormatter;
use serde_json::{Map, Serializer, Value};

use super::server::NAME;
use super::shell_word;
use crate::flavour::Flavour;
use crate::install;
use crate::project::{MANIFEST, Project};
use crate::registry::Registry;
use crate::tailwind::newline_of;
use crate::{ProjectOptions, RegistryOptions};

/// The editors start the server through Cargo, as `cargo ndekoui mcp`.
const COMMAND: &str = "cargo";
const SUBCOMMAND: [&str; 2] = ["ndekoui", "mcp"];
const JSON_SERVERS: &str = "mcpServers";
const STDIO: &str = "stdio";
const DEFAULT_INDENT: &str = "  ";
/// Cursor puts the folder that holds `.cursor/mcp.json` in its place. Its
/// documentation does not say which folder it starts a server in, so the
/// server is told where the project is.
const CURSOR_FOLDER: &str = "${workspaceFolder}";

#[derive(Args)]
pub struct SetupArgs {
    /// The editor to set up
    #[arg(long, value_enum)]
    client: Client,

    /// Replace the server's entry when it differs, even if you changed it
    #[arg(long)]
    overwrite: bool,

    /// Show what would be written, and write nothing
    #[arg(long)]
    dry_run: bool,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Client {
    /// Claude Code, through the project's .mcp.json
    Claude,
    /// Cursor, through .cursor/mcp.json
    Cursor,
    /// VS Code, through the project's .mcp.json, which its Copilot agent reads
    Vscode,
    /// Codex, through the project's .codex/config.toml
    Codex,
}

/// What `mcp init` does with the server's entry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    /// The file does not exist yet.
    Create,
    /// The file exists, without the server.
    Add,
    /// The file already starts the server this way.
    Same,
    /// The server's entry differs, and `--overwrite` replaces it.
    Replace,
    /// The server's entry differs, and stays: it may hold the user's changes.
    Keep,
}

/// The editor's file as `mcp init` leaves it.
struct Setting {
    action: Action,
    /// The whole file, as it is written when the action writes.
    content: String,
}

pub fn run(arguments: &SetupArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let registry = Registry::open(&arguments.registry.registry)?;
    let client = arguments.client;
    let words = server_arguments(arguments, &project, &registry);
    let target = client.target();
    install::check_inside(&project.root, target)?;
    let path = project.root.join(target);
    let current = read_setting(&path, target)?;
    let overwrite = arguments.overwrite;
    let setting = match client {
        Client::Claude | Client::Cursor | Client::Vscode => {
            json_setting(current.as_deref(), &words, overwrite, target)?
        }
        Client::Codex => codex::toml_setting(current.as_deref(), &words, overwrite, target)?,
    };
    let command_line = command_line(&words);

    let title = client.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for {title} in {place}, nothing written (--dry-run):");
    } else {
        println!("Setting {title} up in {place}:");
    }
    let label = setting.action.label();
    println!("  {label:<7}  {target}  {NAME}");
    let is_kept = setting.action == Action::Keep;
    if is_kept {
        println!(
            "keep: {target} already starts {NAME} another way, which may be your change. Pass --overwrite to start it with `{command_line}`."
        );
        return Ok(());
    }
    if arguments.dry_run {
        println!("{title} would start the server with `{command_line}`.");
        return Ok(());
    }
    if setting.action.writes() {
        write_setting(&path, &setting.content, target)?;
        println!("{target} written: {title} starts the server with `{command_line}`.");
    } else {
        println!("{target} already starts the server with `{command_line}`: nothing to write.");
    }
    println!("{}", client.note());
    Ok(())
}

/// What the editor passes to Cargo: the subcommand, then what the server
/// cannot find on its own.
fn server_arguments(arguments: &SetupArgs, project: &Project, registry: &Registry) -> Vec<String> {
    let mut words = Vec::new();
    for word in SUBCOMMAND {
        words.push(word.to_string());
    }
    let is_cursor = arguments.client == Client::Cursor;
    if is_cursor {
        let manifest = format!("{CURSOR_FOLDER}/{MANIFEST}");
        words.push(String::from("--manifest-path"));
        words.push(manifest);
    }
    let is_found = manifest_gives(&arguments.project, project.flavour);
    if !is_found {
        words.push(String::from("--flavour"));
        words.push(project.flavour.name().to_string());
    }
    if let Some(location) = registry.option_value() {
        words.push(String::from("--registry"));
        words.push(location);
    }
    words
}

/// Whether the project's `Cargo.toml` gives this flavour without `--flavour`.
fn manifest_gives(options: &ProjectOptions, flavour: Flavour) -> bool {
    let own = ProjectOptions {
        manifest_path: options.manifest_path.clone(),
        flavour: None,
    };
    let Ok(found) = Project::open(&own) else {
        return false;
    };
    found.flavour == flavour
}

/// The command the editor runs, as a shell would show it.
fn command_line(words: &[String]) -> String {
    let mut line = String::from(COMMAND);
    for word in words {
        let shown = shell_word(word);
        line.push(' ');
        line.push_str(&shown);
    }
    line
}

/// The file's text, or `None` when there is no file yet.
fn read_setting(path: &Path, target: &str) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {target}: {error}")),
    }
}

fn write_setting(path: &Path, content: &str, target: &str) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create the folder of {target}: {error}"))?;
    }
    fs::write(path, content).map_err(|error| format!("Cannot write {target}: {error}"))
}

/// The JSON file with the server under `mcpServers`. The other servers and
/// settings stay, in their order, and the file keeps its indent and its line
/// endings.
fn json_setting(
    current: Option<&str>,
    words: &[String],
    overwrite: bool,
    target: &str,
) -> Result<Setting, String> {
    let server_entry = json_entry(words);
    let Some(text) = current else {
        let mut servers = Map::new();
        servers.insert(NAME.to_string(), server_entry);
        let mut root = Map::new();
        root.insert(JSON_SERVERS.to_string(), Value::Object(servers));
        let document = Value::Object(root);
        let content = json_text(&document, DEFAULT_INDENT, "\n")?;
        let action = Action::Create;
        return Ok(Setting { action, content });
    };
    let by_hand = by_hand_hint(&server_entry);
    let mut document = parse_json(text, target, &by_hand)?;
    let Some(root) = document.as_object_mut() else {
        return Err(format!("{target} does not hold a JSON object. {by_hand}"));
    };
    let servers_value = root.entry(JSON_SERVERS).or_insert_with(empty_object);
    let Some(servers) = servers_value.as_object_mut() else {
        return Err(format!(
            "\"{JSON_SERVERS}\" in {target} is not a JSON object. {by_hand}"
        ));
    };
    let current_entry = servers.get(NAME);
    let action = action_for(current_entry, &server_entry, overwrite);
    if action.writes() {
        servers.insert(NAME.to_string(), server_entry);
    }
    let indent = indent_of(text);
    let newline = newline_of(text);
    let content = json_text(&document, &indent, newline)?;
    Ok(Setting { action, content })
}

/// A blank file reads as an empty object.
fn parse_json(text: &str, target: &str, by_hand: &str) -> Result<Value, String> {
    let is_blank = text.trim().is_empty();
    if is_blank {
        return Ok(empty_object());
    }
    serde_json::from_str(text)
        .map_err(|error| format!("Cannot read {target} as JSON: {error}. {by_hand}"))
}

/// The entry to add when the file cannot take it.
fn by_hand_hint(server_entry: &Value) -> String {
    let compact = server_entry.to_string();
    format!("Fix it, or add this server under \"{JSON_SERVERS}\" yourself: \"{NAME}\": {compact}")
}

fn empty_object() -> Value {
    Value::Object(Map::new())
}

/// `{"type": "stdio", "command": "cargo", "args": [...]}`: the shape each
/// editor that reads JSON takes for a server it starts.
fn json_entry(words: &[String]) -> Value {
    let mut arguments = Vec::new();
    for word in words {
        let argument = Value::String(word.clone());
        arguments.push(argument);
    }
    let mut entry = Map::new();
    entry.insert(String::from("type"), Value::from(STDIO));
    entry.insert(String::from("command"), Value::from(COMMAND));
    entry.insert(String::from("args"), Value::Array(arguments));
    Value::Object(entry)
}

fn action_for(current: Option<&Value>, server_entry: &Value, overwrite: bool) -> Action {
    let Some(current) = current else {
        return Action::Add;
    };
    let is_same = current == server_entry;
    if is_same {
        return Action::Same;
    }
    if overwrite {
        return Action::Replace;
    }
    Action::Keep
}

/// Pretty JSON with the file's indent and line ending, ending with one.
fn json_text(document: &Value, indent: &str, newline: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    let formatter = PrettyFormatter::with_indent(indent.as_bytes());
    let mut serializer = Serializer::with_formatter(&mut bytes, formatter);
    document
        .serialize(&mut serializer)
        .map_err(|error| format!("Cannot write the setting: {error}"))?;
    let text =
        String::from_utf8(bytes).map_err(|error| format!("Cannot write the setting: {error}"))?;
    let mut content = text.replace('\n', newline);
    content.push_str(newline);
    Ok(content)
}

/// The indent of the first indented line, taken as the file's unit.
fn indent_of(text: &str) -> String {
    for line in text.lines() {
        let content = line.trim_start();
        let is_empty = content.is_empty();
        if is_empty {
            continue;
        }
        let width = line.len() - content.len();
        if width > 0 {
            let indent = &line[..width];
            return indent.to_string();
        }
    }
    DEFAULT_INDENT.to_string()
}

impl Client {
    fn title(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Cursor => "Cursor",
            Self::Vscode => "VS Code",
            Self::Codex => "Codex",
        }
    }

    /// The file the editor reads the project's servers from.
    fn target(self) -> &'static str {
        match self {
            Self::Claude | Self::Vscode => ".mcp.json",
            Self::Cursor => ".cursor/mcp.json",
            Self::Codex => ".codex/config.toml",
        }
    }

    /// What the editor does with the file, from its own documentation.
    fn note(self) -> &'static str {
        match self {
            Self::Claude => {
                "Claude Code asks you to approve the servers of .mcp.json the first time it starts in this folder."
            }
            Self::Cursor => {
                "Cursor reads .cursor/mcp.json in the folder it opens, and puts that folder in place of ${workspaceFolder}."
            }
            Self::Vscode => {
                "VS Code starts the servers of .mcp.json once you trust this workspace."
            }
            Self::Codex => {
                "Codex reads the servers of .codex/config.toml once you trust this project."
            }
        }
    }
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Add => "add",
            Self::Same => "same",
            Self::Replace => "replace",
            Self::Keep => "keep",
        }
    }

    fn writes(self) -> bool {
        matches!(self, Self::Create | Self::Add | Self::Replace)
    }
}
