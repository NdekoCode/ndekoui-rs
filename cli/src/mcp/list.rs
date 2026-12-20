//! `list_items`: the items of one kind, narrowed to a category, a page at a
//! time.

use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use super::catalogue::{Entry, ItemKind, Summary};
use super::{Sources, check_length, check_range, json_answer};
use crate::flavour::Flavour;

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 200;
const MAX_CATEGORY_LENGTH: usize = 80;
const CATEGORY_HINT: &str = "Nothing in that category. Call list_categories for the slugs.";

#[derive(Deserialize, JsonSchema)]
pub struct ListArguments {
    kind: ItemKind,
    /// A category or group slug (accordion, heroes, application) or a component family (forms, overlays)
    #[schemars(length(max = MAX_CATEGORY_LENGTH))]
    category: Option<String>,
    #[serde(default)]
    offset: usize,
    #[serde(default = "default_limit")]
    #[schemars(range(min = 1, max = MAX_LIMIT))]
    limit: usize,
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListAnswer<'a> {
    framework: Flavour,
    kind: ItemKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'a str>,
    total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    items: Vec<Summary<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
}

fn default_limit() -> usize {
    DEFAULT_LIMIT
}

pub fn answer(sources: &Sources, arguments: &ListArguments) -> Result<CallToolResult, String> {
    check_range("limit", arguments.limit, 1, MAX_LIMIT)?;
    let category = arguments.category.as_deref();
    if let Some(category) = category {
        check_length("category", category, 0, MAX_CATEGORY_LENGTH)?;
    }
    let catalogue = sources.catalogue(arguments.framework)?;
    let mut matching = Vec::new();
    for entry in &catalogue.entries {
        let is_listed = is_listed(entry, arguments);
        if is_listed {
            matching.push(entry);
        }
    }

    let total = matching.len();
    let offset = arguments.offset;
    let end = offset.saturating_add(arguments.limit);
    let first = offset.min(total);
    let last = end.min(total);
    let page = &matching[first..last];
    let mut items = Vec::new();
    for entry in page {
        let summary = entry.summary();
        items.push(summary);
    }
    let mut answer = ListAnswer {
        framework: catalogue.flavour,
        kind: arguments.kind,
        category,
        total,
        offset: None,
        next_offset: None,
        items,
        hint: None,
    };
    if total == 0 {
        answer.hint = Some(empty_hint(catalogue.flavour, category));
        return json_answer(&answer);
    }
    answer.offset = Some(offset);
    let has_more = end < total;
    if has_more {
        answer.next_offset = Some(end);
    }
    json_answer(&answer)
}

/// An empty category, as the site's `if (category)` reads it, narrows
/// nothing.
fn is_listed(entry: &Entry, arguments: &ListArguments) -> bool {
    let is_of_kind = entry.kind == arguments.kind;
    if !is_of_kind {
        return false;
    }
    let Some(category) = &arguments.category else {
        return true;
    };
    let is_narrowed = !category.is_empty();
    if !is_narrowed {
        return true;
    }
    entry.is_in(category)
}

/// Without a category, an empty answer means the flavour has no item of that
/// kind, which the hosted server's hint about categories would hide.
fn empty_hint(flavour: Flavour, category: Option<&str>) -> String {
    let is_narrowed = category.is_some_and(|category| !category.is_empty());
    if is_narrowed {
        return CATEGORY_HINT.to_string();
    }
    format!("The {} registry has no item of this kind.", flavour.title())
}
