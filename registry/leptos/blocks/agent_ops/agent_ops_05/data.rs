use ndekoui_leptos::json::{JsonValue, json_text};

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

// A fictional server: the address answers nothing.

pub const SERVER_TITLE: &str = "Harbor docs";

const SERVER_NAME: &str = "harbor";

pub const SERVER_URL: &str = "https://mcp.example.dev/mcp";

const LOCAL_COMMAND: &str = "npx";

const LOCAL_ARGS: [&str; 2] = ["-y", "@harbor-example/mcp"];

pub const TOOL_COUNT: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Remote,
    Local,
}

impl Transport {
    /// The value its switch gives it.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Remote => "remote",
            Self::Local => "local",
        }
    }
}

/// The transport its switch value names.
pub fn transport_of(value: &str) -> Transport {
    if value == Transport::Local.value() {
        return Transport::Local;
    }
    Transport::Remote
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Project,
    Everywhere,
}

impl Scope {
    /// The value its switch gives it.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Everywhere => "everywhere",
        }
    }
}

/// The scope its switch value names.
pub fn scope_of(value: &str) -> Scope {
    if value == Scope::Everywhere.value() {
        return Scope::Everywhere;
    }
    Scope::Project
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EditorId {
    ClaudeCode,
    Cursor,
    VsCode,
    Windsurf,
    Zed,
    Codex,
}

impl EditorId {
    /// The value its tile gives it.
    pub const fn value(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Cursor => "cursor",
            Self::VsCode => "vs-code",
            Self::Windsurf => "windsurf",
            Self::Zed => "zed",
            Self::Codex => "codex",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Editor {
    pub id: EditorId,
    pub name: &'static str,
    /// The mark of the editor when the mark set holds it; its initial on a
    /// tile otherwise.
    pub brand: Option<BrandSlug>,
    pub initial: &'static str,
    /// The colour the card takes while it waits for this editor.
    pub series: SeriesSlot,
    /// Said under the switches when the editor keeps one list of servers
    /// for every project.
    pub scope_note: Option<&'static str>,
}

pub static EDITORS: [Editor; 6] = [
    Editor {
        id: EditorId::ClaudeCode,
        name: "Claude Code",
        brand: Some(BrandSlug::ClaudeCode),
        initial: "C",
        series: SeriesSlot::One,
        scope_note: None,
    },
    Editor {
        id: EditorId::Cursor,
        name: "Cursor",
        brand: Some(BrandSlug::Cursor),
        initial: "C",
        series: SeriesSlot::Two,
        scope_note: None,
    },
    Editor {
        id: EditorId::VsCode,
        name: "VS Code",
        brand: None,
        initial: "V",
        series: SeriesSlot::Three,
        scope_note: None,
    },
    Editor {
        id: EditorId::Windsurf,
        name: "Windsurf",
        brand: Some(BrandSlug::Windsurf),
        initial: "W",
        series: SeriesSlot::Four,
        scope_note: Some("Windsurf keeps one list of servers for every project"),
    },
    Editor {
        id: EditorId::Zed,
        name: "Zed",
        brand: Some(BrandSlug::Zed),
        initial: "Z",
        series: SeriesSlot::Five,
        scope_note: None,
    },
    Editor {
        id: EditorId::Codex,
        name: "Codex",
        brand: Some(BrandSlug::Codex),
        initial: "C",
        series: SeriesSlot::One,
        scope_note: Some("Codex keeps its servers in one file for every project"),
    },
];

pub fn editor_of(id: EditorId) -> Editor {
    let found = EDITORS.iter().find(|candidate| candidate.id == id);
    let editor = found.unwrap_or(&EDITORS[0]);
    *editor
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnippetLanguage {
    Bash,
    Json,
    Toml,
    Fields,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snippet {
    /// A terminal, the path of a file, or the settings screen the values go
    /// in.
    pub label: &'static str,
    pub language: SnippetLanguage,
    pub lines: Vec<String>,
    /// What Copy puts on the clipboard.
    pub copy_text: String,
    pub copy_label: &'static str,
}

fn lines_of_json(value: &JsonValue) -> Vec<String> {
    let text = json_text(value);
    let lines = text.split('\n').map(str::to_string);
    lines.collect()
}

fn snippet_of_lines(label: &'static str, language: SnippetLanguage, lines: Vec<String>) -> Snippet {
    let copy_text = lines.join("\n");
    Snippet {
        label,
        language,
        lines,
        copy_text,
        copy_label: "Copy",
    }
}

fn local_command_line() -> String {
    let args = LOCAL_ARGS.join(" ");
    format!("{LOCAL_COMMAND} {args}")
}

/// The arguments as `JSON.stringify` writes them on one line.
fn compact_args() -> String {
    let quoted = LOCAL_ARGS.map(|arg| format!("\"{arg}\""));
    let joined = quoted.join(",");
    format!("[{joined}]")
}

fn args_value() -> JsonValue {
    let args = LOCAL_ARGS.map(JsonValue::from);
    JsonValue::Array(args.to_vec())
}

fn scope_flag_of(scope: Scope) -> &'static str {
    if scope == Scope::Everywhere {
        return " --scope user";
    }
    ""
}

fn claude_code_snippet(transport: Transport, scope: Scope) -> Snippet {
    let scope_flag = scope_flag_of(scope);
    if transport == Transport::Local {
        let command = local_command_line();
        let line = format!("claude mcp add{scope_flag} {SERVER_NAME} -- {command}");
        return snippet_of_lines("Terminal", SnippetLanguage::Bash, vec![line]);
    }
    let line = format!("claude mcp add --transport http{scope_flag} {SERVER_NAME} {SERVER_URL}");
    snippet_of_lines("Terminal", SnippetLanguage::Bash, vec![line])
}

/// `{ [list]: { [SERVER.name]: entry } }`: the server under the list an
/// editor reads.
fn listed_config_of(list: &str, entry: JsonValue) -> JsonValue {
    let servers = JsonValue::object([(SERVER_NAME, entry)]);
    JsonValue::object([(list, servers)])
}

fn mcp_servers_entry_of(transport: Transport) -> JsonValue {
    if transport == Transport::Local {
        let command = JsonValue::from(LOCAL_COMMAND);
        let args = args_value();
        return JsonValue::object([("command", command), ("args", args)]);
    }
    let url = JsonValue::from(SERVER_URL);
    JsonValue::object([("url", url)])
}

fn cursor_path_of(scope: Scope) -> &'static str {
    if scope == Scope::Everywhere {
        return "~/.cursor/mcp.json";
    }
    ".cursor/mcp.json"
}

fn cursor_snippet(transport: Transport, scope: Scope) -> Snippet {
    let entry = mcp_servers_entry_of(transport);
    let config = listed_config_of("mcpServers", entry);
    let lines = lines_of_json(&config);
    snippet_of_lines(cursor_path_of(scope), SnippetLanguage::Json, lines)
}

fn vs_code_entry_of(transport: Transport) -> JsonValue {
    if transport == Transport::Local {
        let kind = JsonValue::from("stdio");
        let command = JsonValue::from(LOCAL_COMMAND);
        let args = args_value();
        return JsonValue::object([("type", kind), ("command", command), ("args", args)]);
    }
    let kind = JsonValue::from("http");
    let url = JsonValue::from(SERVER_URL);
    JsonValue::object([("type", kind), ("url", url)])
}

/// `JSON.stringify({ name: SERVER.name, ...entry })`, on one line.
fn vs_code_compact_config_of(transport: Transport) -> String {
    if transport == Transport::Local {
        let args = compact_args();
        return format!(
            "{{\"name\":\"{SERVER_NAME}\",\"type\":\"stdio\",\"command\":\"{LOCAL_COMMAND}\",\"args\":{args}}}"
        );
    }
    format!("{{\"name\":\"{SERVER_NAME}\",\"type\":\"http\",\"url\":\"{SERVER_URL}\"}}")
}

/// In a workspace VS Code reads a file; for every workspace its command
/// line adds the server to the user profile.
fn vs_code_snippet(transport: Transport, scope: Scope) -> Snippet {
    if scope == Scope::Everywhere {
        let config = vs_code_compact_config_of(transport);
        let line = format!("code --add-mcp '{config}'");
        return snippet_of_lines("Terminal", SnippetLanguage::Bash, vec![line]);
    }
    let entry = vs_code_entry_of(transport);
    let config = listed_config_of("servers", entry);
    let lines = lines_of_json(&config);
    snippet_of_lines(".vscode/mcp.json", SnippetLanguage::Json, lines)
}

fn windsurf_snippet(transport: Transport) -> Snippet {
    if transport == Transport::Local {
        let command = local_command_line();
        let name_line = format!("Name     {SERVER_NAME}");
        let command_line = format!("Command  {command}");
        return Snippet {
            label: "Windsurf, MCP settings",
            language: SnippetLanguage::Fields,
            lines: vec![name_line, command_line],
            copy_text: command,
            copy_label: "Copy the command",
        };
    }
    let name_line = format!("Name       {SERVER_NAME}");
    let transport_line = "Transport  Streamable HTTP".to_string();
    let address_line = format!("Address    {SERVER_URL}");
    Snippet {
        label: "Windsurf, MCP settings",
        language: SnippetLanguage::Fields,
        lines: vec![name_line, transport_line, address_line],
        copy_text: SERVER_URL.to_string(),
        copy_label: "Copy the address",
    }
}

fn zed_path_of(scope: Scope) -> &'static str {
    if scope == Scope::Everywhere {
        return "~/.config/zed/settings.json";
    }
    ".zed/settings.json"
}

fn zed_snippet(transport: Transport, scope: Scope) -> Snippet {
    let entry = mcp_servers_entry_of(transport);
    let config = listed_config_of("context_servers", entry);
    let lines = lines_of_json(&config);
    snippet_of_lines(zed_path_of(scope), SnippetLanguage::Json, lines)
}

fn codex_snippet(transport: Transport) -> Snippet {
    let header = format!("[mcp_servers.{SERVER_NAME}]");
    if transport == Transport::Local {
        let compact = compact_args();
        let args = compact.replace(',', ", ");
        let command_line = format!("command = \"{LOCAL_COMMAND}\"");
        let args_line = format!("args = {args}");
        let lines = vec![header, command_line, args_line];
        return snippet_of_lines("~/.codex/config.toml", SnippetLanguage::Toml, lines);
    }
    let url_line = format!("url = \"{SERVER_URL}\"");
    let lines = vec![header, url_line];
    snippet_of_lines("~/.codex/config.toml", SnippetLanguage::Toml, lines)
}

/// The config each editor reads, in the form its own documentation gives.
pub fn snippet_of(editor_id: EditorId, transport: Transport, scope: Scope) -> Snippet {
    match editor_id {
        EditorId::ClaudeCode => claude_code_snippet(transport, scope),
        EditorId::Cursor => cursor_snippet(transport, scope),
        EditorId::VsCode => vs_code_snippet(transport, scope),
        EditorId::Windsurf => windsurf_snippet(transport),
        EditorId::Zed => zed_snippet(transport, scope),
        EditorId::Codex => codex_snippet(transport),
    }
}
