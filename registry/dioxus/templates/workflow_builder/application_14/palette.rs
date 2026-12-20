use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::catalog::{GROUPS, PaletteEntry, PaletteGroup, group_word_of, palette, press_key_of};
use super::data::model_of;
use super::node_tile::{LogicTile, MarkTile, TileSize};
use super::tools::tool_of;

/// A row is positioned, so the word kept for screen readers inside it stays inside it.
const ROW: &str = "group/entry relative hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-1.5 text-start outline-none transition-[background-color,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] focus-visible:ring-inset active:scale-[0.97]";

const CLEAR: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 absolute end-1 top-1/2 flex size-6 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const PLUS: &str = "text-muted-foreground size-3.5 shrink-0 opacity-0 transition-opacity duration-150 group-hover/entry:opacity-100 group-focus-visible/entry:opacity-100";

fn match_start_of(text: &str, query: &str) -> Option<usize> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    let haystack = text.to_lowercase();
    haystack.find(&needle)
}

fn matches(entry: &PaletteEntry, query: &str) -> bool {
    let is_searching = !query.trim().is_empty();
    if !is_searching {
        return true;
    }
    let start = match_start_of(entry.label(), query);
    start.is_some()
}

fn found_of(query: &str) -> Vec<PaletteEntry> {
    let entries = palette().into_iter().filter(|entry| matches(entry, query));
    entries.collect()
}

fn entries_in(found: &[PaletteEntry], group: PaletteGroup) -> Vec<PaletteEntry> {
    let entries = found.iter().filter(|entry| entry.group() == group);
    entries.cloned().collect()
}

/// The groups the search left something in, each with its entries.
fn groups_of(found: &[PaletteEntry]) -> Vec<(PaletteGroup, Vec<PaletteEntry>)> {
    let groups = GROUPS
        .into_iter()
        .map(|group| (group, entries_in(found, group)));
    let filled = groups.filter(|(_, entries)| !entries.is_empty());
    filled.collect()
}

/// The name cut around the part that answers the search, or None when nothing is marked.
fn match_parts_of(text: &str, query: &str) -> Option<(String, String, String)> {
    let start = match_start_of(text, query)?;
    let needle = query.trim();
    let end = start + needle.len();
    let before = text.get(..start)?;
    let matched = text.get(start..end)?;
    let after = text.get(end..)?;
    Some((before.to_string(), matched.to_string(), after.to_string()))
}

/// The part of a name that answers the search is marked, so it is clear why the entry stayed.
fn matched_text_of(text: &str, query: &str) -> Element {
    let Some((before, matched, after)) = match_parts_of(text, query) else {
        return rsx! { "{text}" };
    };
    rsx! {
        "{before}"
        mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{matched}" }
        "{after}"
    }
}

fn entry_tile_of(entry: &PaletteEntry) -> Element {
    match entry {
        PaletteEntry::Models { model_id, .. } => {
            let model = model_of(*model_id);
            rsx! {
                BrandTile { brand: model.brand }
            }
        }
        PaletteEntry::Tools { tool_id, .. } => {
            let tool = tool_of(*tool_id);
            let mark = tool.mark;
            rsx! {
                MarkTile { mark, size: TileSize::Md }
            }
        }
        PaletteEntry::Logic { logic, .. } => {
            rsx! {
                LogicTile { logic: *logic, size: TileSize::Md }
            }
        }
    }
}

fn hint_of(entry: &PaletteEntry) -> Option<String> {
    if let PaletteEntry::Logic { hint, .. } = entry {
        return Some(hint.clone());
    }
    None
}

fn is_pressed_key(pressed: Option<&'static str>, key: &str) -> bool {
    pressed == Some(key)
}

#[component]
fn EntryRow(
    entry: PaletteEntry,
    query: String,
    #[props(!optional)] pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
) -> Element {
    let press_key = press_key_of(entry.id());
    let is_pressed = is_pressed_key(pressed, &press_key);
    let hint = hint_of(&entry);
    let tile = entry_tile_of(&entry);
    let matched = matched_text_of(entry.label(), &query);
    let class = cn(&[ROW, pressed_quiet_of(is_pressed)]);
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_pick.call(entry.clone()),
            class,
            {tile}
            span { class: "shrink-0 text-[13px] font-medium",
                span { class: "sr-only", "Add " }
                {matched}
            }
            span { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs",
                if let Some(hint) = hint {
                    "{hint}"
                }
            }
            PlusIcon { class: PLUS }
        }
    }
}

#[component]
fn GroupList(
    group: PaletteGroup,
    entries: Vec<PaletteEntry>,
    query: String,
    #[props(!optional)] pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
) -> Element {
    let title_id = use_id();
    let title = group_word_of(group);
    rsx! {
        section { aria_labelledby: title_id.clone(), class: "flex flex-col",
            h3 {
                id: title_id,
                class: "text-muted-foreground flex h-6 items-center px-1.5 text-xs font-medium",
                "{title}"
            }
            ul { class: "flex flex-col",
                for entry in entries {
                    li { key: "{entry.id()}",
                        EntryRow {
                            entry: entry.clone(),
                            query: query.clone(),
                            pressed,
                            on_pick,
                        }
                    }
                }
            }
        }
    }
}

/// The steps a flow can be made of, by group, with a search. Enter in the search adds the first
/// step it found; `placement` says where a picked step goes: "After Track the parcel".
#[component]
pub fn Palette(
    placement: String,
    #[props(!optional)] pressed: Option<&'static str>,
    on_pick: EventHandler<PaletteEntry>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut query = use_signal(String::new);
    let typed = query();
    let found = found_of(&typed);
    let has_query = !typed.is_empty();
    let has_nothing = found.is_empty();
    let first = found.first().cloned();
    let groups = groups_of(&found);
    let pick_first_from_keys = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let is_pick = is_enter && has_query;
        if !is_pick {
            return;
        }
        let Some(first) = first.clone() else {
            return;
        };
        event.prevent_default();
        on_pick.call(first);
    };
    let caller = class.unwrap_or_default();
    let classes = cn(&["flex min-h-0 w-full flex-col gap-2", &caller]);
    let shown_query = typed.trim();
    let no_match_line = format!("No step matches \"{shown_query}\"");
    rsx! {
        div { class: classes,
            div { class: "flex flex-col px-1.5",
                h2 { class: "text-[13px] font-semibold", "Add a step" }
                p { class: "text-muted-foreground truncate text-xs", "{placement}" }
            }
            div { class: "relative shrink-0",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2 top-1/2 size-3.5 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    value: typed.clone(),
                    aria_label: "Search the steps",
                    placeholder: "Search steps",
                    on_value_change: move |value: String| query.set(value),
                    onkeydown: pick_first_from_keys,
                    class: "ps-7 pe-8",
                }
                if has_query {
                    button {
                        r#type: "button",
                        aria_label: "Clear the search",
                        onclick: move |_| query.set(String::new()),
                        class: CLEAR,
                        XIcon { class: "size-3.5" }
                    }
                }
            }
            div { class: "relative -mx-1 flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-1 pb-1",
                for (group, entries) in groups {
                    GroupList {
                        key: "{group_word_of(group)}",
                        group,
                        entries,
                        query: typed.clone(),
                        pressed,
                        on_pick,
                    }
                }
                if has_nothing {
                    div { class: "flex flex-col items-start gap-2 px-1.5 py-2",
                        p { class: "text-muted-foreground text-[13px] break-words",
                            "{no_match_line}"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| query.set(String::new()),
                            "Clear the search"
                        }
                    }
                }
            }
        }
    }
}
