//! `get_install_command`: the `cargo ndekoui add` command that installs
//! items, as the project would run it.

use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use super::{Sources, check_length, json_answer};
use crate::flavour::Flavour;

const MAX_NAMES: usize = 30;
const MAX_NAME_LENGTH: usize = 120;
const NOTE: &str = "Run it inside the project. The theme and every item they need come with them.";

#[derive(Deserialize, JsonSchema)]
pub struct InstallArguments {
    /// Registry names of the items, such as button, accordion-01 or heroes-02
    #[schemars(length(min = 1, max = MAX_NAMES))]
    names: Vec<String>,
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

#[derive(Serialize)]
struct InstallAnswer {
    framework: Flavour,
    command: String,
    note: &'static str,
}

pub fn answer(sources: &Sources, arguments: &InstallArguments) -> Result<CallToolResult, String> {
    let count = arguments.names.len();
    let range = 1..=MAX_NAMES;
    let is_counted = range.contains(&count);
    if !is_counted {
        return Err(format!(
            "names must hold from 1 to {MAX_NAMES} names, not {count}."
        ));
    }
    for name in &arguments.names {
        check_length("name", name, 1, MAX_NAME_LENGTH)?;
    }

    let catalogue = sources.catalogue(arguments.framework)?;
    let mut found = Vec::new();
    let mut unknown = Vec::new();
    for name in &arguments.names {
        let entry = catalogue.find(name);
        match entry {
            Some(entry) => found.push(entry.name.as_str()),
            None => unknown.push(name.as_str()),
        }
    }
    let has_unknown = !unknown.is_empty();
    if has_unknown {
        let listed = unknown.join(", ");
        return Err(format!(
            "Unknown items for {}: {listed}. Call search_items to find their names.",
            catalogue.flavour.title()
        ));
    }
    let command = sources.add_command(catalogue.flavour, &found);
    let answer = InstallAnswer {
        framework: catalogue.flavour,
        command,
        note: NOTE,
    };
    json_answer(&answer)
}
