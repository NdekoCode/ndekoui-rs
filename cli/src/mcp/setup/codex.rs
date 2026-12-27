use toml_edit::{Array, DocumentMut, Item, Table, TableLike, value};

use super::{Access, Action, Server, Setting};
use crate::launcher;
use crate::tailwind::newline_of;

const SERVERS: &str = "mcp_servers";

pub fn toml_setting(
    current: Option<&str>,
    server: &Server,
    overwrite: bool,
    target: &str,
) -> Result<Setting, String> {
    let name = server.name;
    let access = &server.access;
    let by_hand = by_hand_hint(server);
    let text = current.unwrap_or_default();
    let mut document: DocumentMut = text
        .parse()
        .map_err(|error| format!("Cannot read {target} as TOML:\n{error}{by_hand}"))?;
    let servers = servers_of(&mut document, target, &by_hand)?;
    let current_entry = servers.get(name);
    let mut action = action_for(current_entry, access, overwrite);
    let is_new_file = current.is_none();
    if is_new_file {
        action = Action::Create;
    }
    if action.writes() {
        let entry = entry_of(access);
        servers.insert(name, Item::Table(entry));
    }
    let rendered = document.to_string();
    let newline = newline_of(text);
    let content = with_newlines(&rendered, newline);
    Ok(Setting { action, content })
}

fn servers_of<'a>(
    document: &'a mut DocumentMut,
    target: &str,
    by_hand: &str,
) -> Result<&'a mut Table, String> {
    let root = document.as_table_mut();
    let entry = root.entry(SERVERS);
    let servers = entry.or_insert_with(implicit_table);
    servers.as_table_mut().ok_or_else(|| {
        format!("`{SERVERS}` in {target} is written on one line, or is not a table. {by_hand}")
    })
}

fn implicit_table() -> Item {
    let mut table = Table::new();
    table.set_implicit(true);
    Item::Table(table)
}

fn action_for(current: Option<&Item>, access: &Access, overwrite: bool) -> Action {
    let Some(current) = current else {
        return Action::Add;
    };
    let is_same = is_same_entry(current, access);
    if is_same {
        return Action::Same;
    }
    if overwrite {
        return Action::Replace;
    }
    Action::Keep
}

fn is_same_entry(current: &Item, access: &Access) -> bool {
    let Some(table) = current.as_table_like() else {
        return false;
    };
    let key_count = table.len();
    let words = match access {
        Access::Program(words) => words,
        Access::Address(address) => {
            let url = table.get("url").and_then(Item::as_str);
            return key_count == 1 && url == Some(*address);
        }
    };
    let has_two_keys = key_count == 2;
    let is_command = has_command(table);
    let is_arguments = has_arguments(table, words);
    has_two_keys && is_command && is_arguments
}

fn has_command(table: &dyn TableLike) -> bool {
    let item = table.get("command");
    let command = item.and_then(Item::as_str);
    command == Some(launcher::command())
}

fn has_arguments(table: &dyn TableLike, words: &[String]) -> bool {
    let item = table.get("args");
    let Some(array) = item.and_then(Item::as_array) else {
        return false;
    };
    let mut texts = Vec::new();
    for argument in array.iter() {
        let Some(text) = argument.as_str() else {
            return false;
        };
        texts.push(text);
    }
    texts == words
}

fn entry_of(access: &Access) -> Table {
    let mut entry = Table::new();
    let words = match access {
        Access::Program(words) => words,
        Access::Address(address) => {
            entry.insert("url", value(*address));
            return entry;
        }
    };
    let mut arguments = Array::new();
    for word in words {
        arguments.push(word.as_str());
    }
    entry.insert("command", value(launcher::command()));
    entry.insert("args", value(arguments));
    entry
}

fn by_hand_hint(server: &Server) -> String {
    let mut document = DocumentMut::new();
    let mut servers = Table::new();
    servers.set_implicit(true);
    let entry = entry_of(&server.access);
    servers.insert(server.name, Item::Table(entry));
    document.insert(SERVERS, Item::Table(servers));
    let rendered = document.to_string();
    let lines = rendered.trim_end();
    format!("Fix it, or add these lines to it yourself:\n{lines}")
}

fn with_newlines(text: &str, newline: &str) -> String {
    let unified = text.replace("\r\n", "\n");
    let uses_lf = newline == "\n";
    if uses_lf {
        return unified;
    }
    unified.replace('\n', newline)
}
