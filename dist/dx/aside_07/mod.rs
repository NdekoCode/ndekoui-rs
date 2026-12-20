use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use self::parts::motion::row_variants_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::kbd::{Kbd, KbdGroup};

/// Each stroke is a set of keys pressed together; several strokes are
/// pressed one after the other.
struct Shortcut {
    label: &'static str,
    strokes: &'static [&'static [&'static str]],
}

struct ShortcutGroup {
    title: &'static str,
    shortcuts: &'static [Shortcut],
}

static GROUPS: [ShortcutGroup; 3] = [
    ShortcutGroup {
        title: "General",
        shortcuts: &[
            Shortcut {
                label: "Open the command menu",
                strokes: &[&["⌘", "K"]],
            },
            Shortcut {
                label: "Search tasks",
                strokes: &[&["/"]],
            },
            Shortcut {
                label: "Show keyboard shortcuts",
                strokes: &[&["?"]],
            },
        ],
    },
    ShortcutGroup {
        title: "Navigation",
        shortcuts: &[
            Shortcut {
                label: "Go to the inbox",
                strokes: &[&["G"], &["I"]],
            },
            Shortcut {
                label: "Go to my tasks",
                strokes: &[&["G"], &["T"]],
            },
            Shortcut {
                label: "Go to timesheets",
                strokes: &[&["G"], &["S"]],
            },
            Shortcut {
                label: "Next task",
                strokes: &[&["J"]],
            },
            Shortcut {
                label: "Previous task",
                strokes: &[&["K"]],
            },
        ],
    },
    ShortcutGroup {
        title: "Tasks",
        shortcuts: &[
            Shortcut {
                label: "Create a task",
                strokes: &[&["C"]],
            },
            Shortcut {
                label: "Assign to me",
                strokes: &[&["I"]],
            },
            Shortcut {
                label: "Change the status",
                strokes: &[&["S"]],
            },
            Shortcut {
                label: "Set the priority",
                strokes: &[&["P"]],
            },
            Shortcut {
                label: "Start or stop the timer",
                strokes: &[&["T"]],
            },
            Shortcut {
                label: "Copy the task link",
                strokes: &[&["⌘", "⇧", "C"]],
            },
        ],
    },
];

const SEARCH_ICON: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2";

fn normalized(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_lowercase()
}

fn matches_query(shortcut: &Shortcut, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let label = shortcut.label.to_lowercase();
    label.contains(query)
}

fn match_count_label(count: usize) -> String {
    if count == 1 {
        return "1 shortcut".to_string();
    }
    format!("{count} shortcuts")
}

/// The indices of a group's shortcuts that match the query.
fn matching_shortcuts_of(group: &ShortcutGroup, query: &str) -> Vec<usize> {
    let shortcuts = group.shortcuts.iter().enumerate();
    let matching = shortcuts.filter(|(_, shortcut)| matches_query(shortcut, query));
    matching.map(|(index, _)| index).collect()
}

/// The indices of the groups with at least one matching shortcut.
fn visible_groups_of(query: &str) -> Vec<usize> {
    let groups = GROUPS.iter().enumerate();
    let visible = groups.filter(|(_, group)| !matching_shortcuts_of(group, query).is_empty());
    visible.map(|(index, _)| index).collect()
}

fn match_count_of(query: &str) -> usize {
    let counts = GROUPS
        .iter()
        .map(|group| matching_shortcuts_of(group, query).len());
    counts.sum()
}

/// The label cut around the first match of the query: before, match,
/// after.
fn match_parts_of(
    label: &'static str,
    query: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    if query.is_empty() {
        return None;
    }
    let lower_label = label.to_lowercase();
    let start = lower_label.find(query)?;
    let end = start + query.len();
    let before = label.get(..start)?;
    let matched = label.get(start..end)?;
    let after = label.get(end..)?;
    Some((before, matched, after))
}

/// A shortcut's label with the first match of the query marked.
#[component]
fn HighlightedLabel(label: &'static str, query: String) -> Element {
    let parts = match_parts_of(label, &query);
    let Some((before, matched, after)) = parts else {
        return rsx! {
            span { "{label}" }
        };
    };
    rsx! {
        span {
            "{before}"
            mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{matched}" }
            "{after}"
        }
    }
}

/// The keys of a shortcut, each stroke after the first preceded by "then".
#[component]
fn Strokes(strokes: &'static [&'static [&'static str]]) -> Element {
    rsx! {
        span { class: "flex shrink-0 items-center gap-1.5",
            for (index, keys) in strokes.iter().enumerate() {
                span { key: "{index}", class: "flex items-center gap-1.5",
                    if index > 0 {
                        span { class: "text-muted-foreground text-[11px]", "then" }
                    }
                    KbdGroup {
                        for key in keys.iter() {
                            Kbd { key: "{key}", "{key}" }
                        }
                    }
                }
            }
        }
    }
}

/// One shortcut row, opening or collapsing as the filter keeps or drops it.
#[component]
fn ShortcutRow(
    group_index: usize,
    shortcut_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let shortcut = &GROUPS[group_index].shortcuts[shortcut_index];
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex min-h-9 items-center gap-3 text-[13px]",
                span { class: "min-w-0 flex-1",
                    HighlightedLabel { label: shortcut.label, query }
                }
                Strokes { strokes: shortcut.strokes }
            }
        }
    }
}

/// A group of shortcuts with its title, holding only the matching rows.
#[component]
fn GroupSection(
    group_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let group = &GROUPS[group_index];
    let matching = matching_shortcuts_of(group, &query);
    let rows = use_presence_list(&matching, |index: &usize| *index, PresenceMode::Sync);
    let shortcut_rows = rows.rows();
    rsx! {
        section {
            aria_label: group.title,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            h3 { class: "text-muted-foreground pt-3 pb-1 text-xs font-medium", "{group.title}" }
            ul { class: "flex flex-col",
                for row in shortcut_rows {
                    ShortcutRow {
                        key: "{row.key}",
                        group_index,
                        shortcut_index: row.item,
                        presence: row.presence,
                        motion,
                        query: query.clone(),
                    }
                }
            }
        }
    }
}

/// The shortcuts, filtered by what the field holds, each group and row
/// opening or collapsing as the filter changes.
#[component]
fn KeyboardShortcuts() -> Element {
    let mut query = use_signal(String::new);
    let search_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let typed = query();
    let normalized_query = normalized(&typed);
    let match_count = match_count_of(&normalized_query);
    let has_matches = match_count > 0;
    let empty_presence = use_presence(!has_matches, row_variants);
    let visible_groups = visible_groups_of(&normalized_query);
    let rows = use_presence_list(&visible_groups, |index: &usize| *index, PresenceMode::Sync);
    let group_rows = rows.rows();
    let count_label = match_count_label(match_count);
    let trimmed = typed.trim();
    let empty_message = format!("No shortcut matches “{trimmed}”");
    let change_query = move |next: String| query.set(next);
    let clear_query = move |_: MouseEvent| query.set(String::new());
    rsx! {
        div { class: "flex flex-col gap-5 p-5",
            div { class: "flex items-start gap-3",
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    AsideTitle { "Keyboard shortcuts" }
                    AsideDescription { "{count_label}" }
                }
                AsideCloseButton { label: "Close shortcuts", class: "-mt-1 -mr-2" }
            }
            div { class: "relative",
                label { r#for: "{search_id}", class: "sr-only", "Filter shortcuts" }
                SearchIcon { class: SEARCH_ICON }
                Input {
                    id: "{search_id}",
                    r#type: "search",
                    value: "{typed}",
                    placeholder: "Filter by action",
                    on_value_change: change_query,
                    class: "pl-8",
                }
            }
            div { class: "-mt-3 flex flex-col",
                if empty_presence.is_mounted() {
                    div {
                        style: empty_presence.style(),
                        "data-ndekoui-presence": empty_presence.mark(),
                        onmounted: move |event| empty_presence.on_mounted(event),
                        div { class: "flex flex-col items-start gap-2 pt-3",
                            p { class: "text-[13px]", "{empty_message}" }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: clear_query,
                                XIcon {}
                                "Clear filter"
                            }
                        }
                    }
                }
                for row in group_rows {
                    GroupSection {
                        key: "{row.key}",
                        group_index: row.item,
                        presence: row.presence,
                        motion: row_variants,
                        query: normalized_query.clone(),
                    }
                }
            }
        }
    }
}

fn keyboard_shortcuts(_: ()) -> Element {
    rsx! {
        KeyboardShortcuts {}
    }
}

/// A keyboard shortcuts panel with a filter that highlights the matching
/// words.
#[component]
pub fn Aside07() -> Element {
    rsx! {
        AsidePreview {
            trigger_label: "Open keyboard shortcuts",
            content: keyboard_shortcuts,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
