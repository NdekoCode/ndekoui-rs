use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use super::parts::motion::row_variants_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::{Kbd, KbdGroup};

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
fn HighlightedLabel(label: &'static str, #[prop(into)] query: Signal<String>) -> impl IntoView {
    let content = move || {
        let parts = match_parts_of(label, &query.get());
        let Some((before, matched, after)) = parts else {
            return label.into_any();
        };
        view! {
            {before}
            <mark class="bg-primary/15 text-foreground rounded-[3px]">{matched}</mark>
            {after}
        }
        .into_any()
    };
    view! { <span>{content}</span> }.into_any()
}

/// The keys of a shortcut, each stroke after the first preceded by "then".
#[component]
fn Strokes(strokes: &'static [&'static [&'static str]]) -> impl IntoView {
    let stroke_views = strokes
        .iter()
        .enumerate()
        .map(|(index, keys)| {
            let is_follow_up = index > 0;
            let key_views = keys
                .iter()
                .map(|key| view! { <Kbd>{*key}</Kbd> })
                .collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    {is_follow_up.then(|| view! { <span class="text-muted-foreground text-[11px]">"then"</span> })}
                    <KbdGroup>{key_views}</KbdGroup>
                </span>
            }
            .into_any()
        })
        .collect_view();
    view! { <span class="flex shrink-0 items-center gap-1.5">{stroke_views}</span> }.into_any()
}

/// One shortcut row, opening or collapsing as the filter keeps or drops it.
#[component]
fn ShortcutRow(
    group_index: usize,
    shortcut_index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    query: Signal<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shortcut = &GROUPS[group_index].shortcuts[shortcut_index];
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="flex min-h-9 items-center gap-3 text-[13px]">
                <span class="min-w-0 flex-1">
                    <HighlightedLabel label=shortcut.label query=query />
                </span>
                <Strokes strokes=shortcut.strokes />
            </div>
        </li>
    }
    .into_any()
}

/// A group of shortcuts with its title, holding only the matching rows.
#[component]
fn GroupSection(
    group_index: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    query: Signal<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let group = &GROUPS[group_index];
    let matching = Signal::derive(move || {
        let query = query.get();
        matching_shortcuts_of(&GROUPS[group_index], &query)
    });
    let rows = use_presence_list(matching, |index: &usize| *index, PresenceMode::Sync);
    view! {
        <section
            aria-label=group.title
            style=move || presence.style()
            node_ref=presence.node()
        >
            <h3 class="text-muted-foreground pt-3 pb-1 text-xs font-medium">{group.title}</h3>
            <ul class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <ShortcutRow
                        group_index=group_index
                        shortcut_index=row.item
                        presence=row.presence
                        motion=motion
                        query=query
                    />
                </For>
            </ul>
        </section>
    }
    .into_any()
}

/// The shortcuts, filtered by what the field holds, each group and row
/// opening or collapsing as the filter changes.
#[component]
fn KeyboardShortcuts() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let search_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let normalized_query = Signal::derive(move || normalized(&query.get()));
    let match_count = Signal::derive(move || match_count_of(&normalized_query.get()));
    let has_matches = move || match_count.get() > 0;
    let is_empty = Signal::derive(move || !has_matches());
    let empty_presence = use_presence(is_empty, row_variants);
    let visible_groups = Signal::derive(move || visible_groups_of(&normalized_query.get()));
    let group_rows = use_presence_list(visible_groups, |index: &usize| *index, PresenceMode::Sync);
    let count_label = move || match_count_label(match_count.get());
    let value = Signal::derive(move || query.get());
    let change_query = Callback::new(move |next: String| query.set(next));
    let clear_query = move |_: ev::MouseEvent| query.set(String::new());
    let empty_message = move || {
        let text = query.get();
        let trimmed = text.trim();
        format!("No shortcut matches “{trimmed}”")
    };
    // Each block draws as one erased view, so the panel's view type stays
    // within the compiler's depth limit.
    let header = view! {
        <div class="flex items-start gap-3">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <AsideTitle>"Keyboard shortcuts"</AsideTitle>
                <AsideDescription>{count_label}</AsideDescription>
            </div>
            <AsideCloseButton label="Close shortcuts" class="-mt-1 -mr-2" />
        </div>
    }
    .into_any();
    let search_field = view! {
        <div class="relative">
            <label for=search_id.clone() class="sr-only">
                "Filter shortcuts"
            </label>
            <SearchIcon class=SEARCH_ICON />
            <Input
                id=search_id
                value=value
                on_value_change=change_query
                class="pl-8"
                attr:r#type="search"
                attr:placeholder="Filter by action"
            />
        </div>
    }
    .into_any();
    let empty_state = view! {
        <Show when=move || empty_presence.is_mounted()>
            <div style=move || empty_presence.style() node_ref=empty_presence.node()>
                <div class="flex flex-col items-start gap-2 pt-3">
                    <p class="text-[13px]">{empty_message}</p>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=clear_query>
                        <XIcon />
                        "Clear filter"
                    </Button>
                </div>
            </div>
        </Show>
    }
    .into_any();
    let groups = view! {
        <For each=move || group_rows.rows() key=|row| row.key let:row>
            <GroupSection
                group_index=row.item
                presence=row.presence
                motion=row_variants
                query=normalized_query
            />
        </For>
    }
    .into_any();
    view! {
        <div class="flex flex-col gap-5 p-5">
            {header}
            {search_field}
            <div class="-mt-3 flex flex-col">
                {empty_state}
                {groups}
            </div>
        </div>
    }
}

/// A keyboard shortcuts panel with a filter that highlights the matching
/// words.
#[component]
pub fn Aside07() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open keyboard shortcuts">
            <KeyboardShortcuts />
        </AsidePreview>
    }
}
