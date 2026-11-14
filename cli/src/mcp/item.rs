//! `get_item`: one item with the source of its files. A large item sends its
//! first files and lists the rest, to be read one at a time.

use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::catalogue::Summary;
use super::{Sources, check_length, json_text};
use crate::flavour::Flavour;
use crate::registry::{ItemFile, PUBLIC_ADDRESS};

const MAX_NAME_LENGTH: usize = 120;
const MAX_FILE_LENGTH: usize = 300;
/// Past this many characters of source, `get_item` lists the remaining files
/// instead of sending them.
const SOURCE_BUDGET: usize = 60_000;
const HELD_HINT: &str = "Call get_item again with file set to one of filesNotSent to read it.";

#[derive(Deserialize, JsonSchema)]
pub struct ItemArguments {
    /// Registry name of an item, such as button, accordion-01 or heroes-02
    #[schemars(length(min = 1, max = MAX_NAME_LENGTH))]
    name: String,
    /// Path of one file from a previous get_item answer, to read only that file
    #[schemars(length(max = MAX_FILE_LENGTH))]
    file: Option<String>,
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

/// What the item is and needs, sent before the source of its files.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Header<'a> {
    framework: Flavour,
    #[serde(flatten)]
    summary: Summary<'a>,
    #[serde(rename = "type")]
    item_type: &'a str,
    preview_url: Option<&'a str>,
    full_page_url: Option<&'a str>,
    install: String,
    dependencies: &'a [Value],
    registry_dependencies: Vec<String>,
    files: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files_not_sent: Vec<HeldFile<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<&'static str>,
}

#[derive(Serialize)]
struct HeldFile<'a> {
    path: &'a str,
    characters: usize,
}

pub fn answer(sources: &Sources, arguments: &ItemArguments) -> Result<CallToolResult, String> {
    check_length("name", &arguments.name, 1, MAX_NAME_LENGTH)?;
    let wanted_file = arguments.file.as_deref();
    if let Some(file) = wanted_file {
        check_length("file", file, 0, MAX_FILE_LENGTH)?;
    }
    let catalogue = sources.catalogue(arguments.framework)?;
    let Some(entry) = catalogue.find(&arguments.name) else {
        return Err(format!(
            "No ndekoui item for {} is named \"{}\". Call search_items with what it does, or list_items with a kind, to find its name.",
            catalogue.flavour.title(),
            arguments.name
        ));
    };
    let item = sources
        .registry
        .named_item(catalogue.flavour, &entry.name)?;
    if let Some(wanted) = wanted_file {
        let is_named = !wanted.is_empty();
        if is_named {
            return one_file(&item.name, &item.files, wanted);
        }
    }

    let (sent, held) = split_by_budget(&item.files);
    let mut registry_dependencies = Vec::new();
    for address in &item.registry_dependencies {
        let name = dependency_name(catalogue.flavour, address);
        registry_dependencies.push(name);
    }
    let mut files = Vec::new();
    for file in &item.files {
        files.push(file.target.as_str());
    }
    let mut files_not_sent = Vec::new();
    for file in &held {
        let characters = characters_of(file);
        let held_file = HeldFile {
            path: &file.target,
            characters,
        };
        files_not_sent.push(held_file);
    }
    let has_held = !files_not_sent.is_empty();
    let hint = has_held.then_some(HELD_HINT);
    let names = [entry.name.as_str()];
    let header = Header {
        framework: catalogue.flavour,
        summary: entry.summary(),
        item_type: &item.item_type,
        preview_url: entry.preview_url.as_deref(),
        full_page_url: entry.full_page_url.as_deref(),
        install: sources.add_command(catalogue.flavour, &names),
        dependencies: &item.dependencies,
        registry_dependencies,
        files,
        files_not_sent,
        hint,
    };
    let header_text = json_text(&header)?;
    let header_block = ContentBlock::text(header_text);
    let mut blocks = vec![header_block];
    for file in sent {
        let block = file_block(file);
        blocks.push(block);
    }
    Ok(CallToolResult::success(blocks))
}

/// The file named by its installed path, its path in the registry, or the end
/// of its installed path.
fn one_file(item: &str, files: &[ItemFile], wanted: &str) -> Result<CallToolResult, String> {
    for file in files {
        let is_wanted = matches_path(file, wanted);
        if is_wanted {
            let block = file_block(file);
            return Ok(CallToolResult::success(vec![block]));
        }
    }
    let mut targets = Vec::new();
    for file in files {
        targets.push(file.target.as_str());
    }
    let listed = targets.join(", ");
    Err(format!(
        "{item} has no file \"{wanted}\". Its files: {listed}"
    ))
}

fn matches_path(file: &ItemFile, wanted: &str) -> bool {
    let is_target = file.target == wanted;
    let is_source = file.path == wanted;
    let suffix = format!("/{wanted}");
    let ends_with_wanted = file.target.ends_with(&suffix);
    is_target || is_source || ends_with_wanted
}

/// Files go out in order until the budget is spent. The first one always
/// goes, so a large file stays readable, and none goes after a held one.
fn split_by_budget(files: &[ItemFile]) -> (Vec<&ItemFile>, Vec<&ItemFile>) {
    let mut sent = Vec::new();
    let mut held = Vec::new();
    let mut used = 0;
    for file in files {
        let size = characters_of(file);
        let used_with_file = used + size;
        let fits_budget = used_with_file <= SOURCE_BUDGET;
        let is_first = sent.is_empty();
        let is_after_held_file = !held.is_empty();
        let is_allowed = fits_budget || is_first;
        let can_send = is_allowed && !is_after_held_file;
        if can_send {
            sent.push(file);
            used = used_with_file;
            continue;
        }
        held.push(file);
    }
    (sent, held)
}

/// The size the hosted server reads from `content.length`: UTF-16 units, so
/// a character outside the Basic Multilingual Plane, such as an emoji, counts
/// twice.
fn characters_of(file: &ItemFile) -> usize {
    let units = file.content.encode_utf16();
    units.count()
}

fn file_block(file: &ItemFile) -> ContentBlock {
    let language = language_of(&file.target);
    let text = format!(
        "File: {}\n```{language}\n{}\n```",
        file.target, file.content
    );
    ContentBlock::text(text)
}

/// The fence language of a file, from the end of its path.
fn language_of(path: &str) -> &'static str {
    let mut parts = path.rsplit('.');
    let extension = parts.next().unwrap_or_default();
    match extension {
        "rs" => "rust",
        "css" => "css",
        "toml" => "toml",
        "json" => "json",
        "svg" => "svg",
        _ => "",
    }
}

/// `https://ui.ndekocode.dev/r/rs/leptos/theme.json` is `theme` for Leptos;
/// an address of another registry stays as it is.
fn dependency_name(flavour: Flavour, address: &str) -> String {
    let prefix = format!("{PUBLIC_ADDRESS}{}/", flavour.name());
    let file = address.strip_prefix(prefix.as_str());
    let name = file.and_then(|file| file.strip_suffix(".json"));
    let shown = name.unwrap_or(address);
    shown.to_string()
}
