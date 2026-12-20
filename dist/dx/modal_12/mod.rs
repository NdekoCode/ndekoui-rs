use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowUpRightIcon, ChevronDownIcon, CircleDashedIcon, FolderIcon, HistoryIcon, LayersIcon,
    SearchIcon, UserIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::kbd::Kbd;

use self::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use self::parts::motion::{SwapKind, row_variants_of};
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FilterKey {
    Status,
    Assignee,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FilterOption {
    value: &'static str,
    label: &'static str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Filters {
    status: Option<&'static str>,
    assignee: Option<&'static str>,
    project: Option<&'static str>,
}

impl Filters {
    fn value_of(&self, key: FilterKey) -> Option<&'static str> {
        match key {
            FilterKey::Status => self.status,
            FilterKey::Assignee => self.assignee,
            FilterKey::Project => self.project,
        }
    }

    fn set(&mut self, key: FilterKey, value: Option<&'static str>) {
        let slot = match key {
            FilterKey::Status => &mut self.status,
            FilterKey::Assignee => &mut self.assignee,
            FilterKey::Project => &mut self.project,
        };
        *slot = value;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecentSearch {
    id: String,
    text: String,
    scope: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    CircleDashed,
    User,
    Folder,
    Layers,
}

struct Filter {
    key: FilterKey,
    label: &'static str,
    glyph: Glyph,
    options: &'static [FilterOption],
}

#[derive(PartialEq)]
struct Suggestion {
    id: &'static str,
    label: &'static str,
    line: &'static str,
    color: &'static str,
    glyph: Glyph,
}

const ANY: &str = "any";

const STATUS_OPTIONS: [FilterOption; 4] = [
    FilterOption {
        value: "todo",
        label: "Todo",
    },
    FilterOption {
        value: "in-progress",
        label: "In progress",
    },
    FilterOption {
        value: "in-review",
        label: "In review",
    },
    FilterOption {
        value: "done",
        label: "Done",
    },
];

const ASSIGNEE_OPTIONS: [FilterOption; 4] = [
    FilterOption {
        value: "amara",
        label: "Amara",
    },
    FilterOption {
        value: "lucas",
        label: "Lucas",
    },
    FilterOption {
        value: "priya",
        label: "Priya",
    },
    FilterOption {
        value: "mateo",
        label: "Mateo",
    },
];

const PROJECT_OPTIONS: [FilterOption; 3] = [
    FilterOption {
        value: "onboarding",
        label: "Onboarding",
    },
    FilterOption {
        value: "billing",
        label: "Billing",
    },
    FilterOption {
        value: "reports",
        label: "Reports",
    },
];

const FILTERS: [Filter; 3] = [
    Filter {
        key: FilterKey::Status,
        label: "Status",
        glyph: Glyph::CircleDashed,
        options: &STATUS_OPTIONS,
    },
    Filter {
        key: FilterKey::Assignee,
        label: "Assignee",
        glyph: Glyph::User,
        options: &ASSIGNEE_OPTIONS,
    },
    Filter {
        key: FilterKey::Project,
        label: "Project",
        glyph: Glyph::Folder,
        options: &PROJECT_OPTIONS,
    },
];

const FIRST_FILTERS: Filters = Filters {
    status: None,
    assignee: None,
    project: Some("billing"),
};

/// The id, text and scope of each search kept at first.
const FIRST_RECENT: [(&str, &str, &str); 4] = [
    ("recent-1", "invoice rounding", "Billing · Mateo"),
    ("recent-2", "onboarding checklist", "In progress"),
    ("recent-3", "timesheet export", "Reports"),
    ("recent-4", "contrast audit", "Done · Amara"),
];

const SUGGESTIONS: [Suggestion; 3] = [
    Suggestion {
        id: "onboarding",
        label: "Onboarding",
        line: "Project · 14 open tasks",
        color: "var(--primary)",
        glyph: Glyph::Folder,
    },
    Suggestion {
        id: "billing",
        label: "Billing",
        line: "Project · 6 open tasks",
        color: "var(--success)",
        glyph: Glyph::Folder,
    },
    Suggestion {
        id: "my-week",
        label: "Due this week",
        line: "Saved view · yours",
        color: "var(--warning)",
        glyph: Glyph::Layers,
    },
];

const SEARCH_GLYPH: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2";

const RECENT_BUTTON: &str = "focus-visible:ring-ring/25 flex h-full min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-md px-2 text-left outline-none focus-visible:ring-[3px]";

const KEEP_BUTTON: &str = "bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-9 cursor-pointer items-center gap-2.5 rounded-md px-2 text-left outline-none focus-visible:ring-[3px]";

const SUGGESTION_LINK: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-10 items-center gap-2.5 rounded-md px-2 outline-none focus-visible:ring-[3px]";

const EMPTY_LINE: &str = "No recent searches. What you search for with Enter shows up here";

fn first_recent() -> Vec<RecentSearch> {
    let searches = FIRST_RECENT.iter().map(|(id, text, scope)| RecentSearch {
        id: id.to_string(),
        text: text.to_string(),
        scope: scope.to_string(),
    });
    searches.collect()
}

fn label_of_option(options: &[FilterOption], value: Option<&str>) -> Option<&'static str> {
    let value = value?;
    let mut candidates = options.iter();
    let option = candidates.find(|candidate| candidate.value == value);
    option.map(|option| option.label)
}

fn pill_label_of(label: &str, picked_label: Option<&str>) -> String {
    let Some(picked_label) = picked_label else {
        return label.to_string();
    };
    format!("{label}: {picked_label}")
}

fn scope_of(filters: &Filters) -> String {
    let mut labels = Vec::new();
    for filter in FILTERS.iter() {
        let value = filters.value_of(filter.key);
        let picked = label_of_option(filter.options, value);
        if let Some(picked) = picked {
            labels.push(picked);
        }
    }
    if labels.is_empty() {
        return "Everywhere".to_string();
    }
    labels.join(" · ")
}

fn recent_count_label_of(count: usize) -> String {
    if count == 0 {
        return "Nothing kept on this device".to_string();
    }
    if count == 1 {
        return "1 search kept on this device".to_string();
    }
    format!("{count} searches kept on this device")
}

fn trigger_tone_of(is_set: bool) -> &'static str {
    if is_set {
        return "text-primary-ink";
    }
    ""
}

fn matching_of(searches: &[RecentSearch], lowered: &str) -> Vec<RecentSearch> {
    let matching = searches
        .iter()
        .filter(|search| search.text.contains(lowered));
    matching.cloned().collect()
}

/// Puts `kept` first, without an older search of the same text.
fn keep_first(searches: &mut Vec<RecentSearch>, kept: RecentSearch) {
    searches.retain(|search| search.text != kept.text);
    searches.insert(0, kept);
}

fn filter_glyph_of(glyph: Glyph) -> Element {
    match glyph {
        Glyph::CircleDashed => rsx! {
            CircleDashedIcon {}
        },
        Glyph::User => rsx! {
            UserIcon {}
        },
        Glyph::Folder => rsx! {
            FolderIcon {}
        },
        Glyph::Layers => rsx! {
            LayersIcon {}
        },
    }
}

fn suggestion_glyph_of(glyph: Glyph) -> Element {
    match glyph {
        Glyph::CircleDashed => rsx! {
            CircleDashedIcon { class: "size-3", stroke_width: 2.25 }
        },
        Glyph::User => rsx! {
            UserIcon { class: "size-3", stroke_width: 2.25 }
        },
        Glyph::Folder => rsx! {
            FolderIcon { class: "size-3", stroke_width: 2.25 }
        },
        Glyph::Layers => rsx! {
            LayersIcon { class: "size-3", stroke_width: 2.25 }
        },
    }
}

fn option_value_of(options: &[FilterOption], next_value: &str) -> Option<&'static str> {
    let mut candidates = options.iter();
    let option = candidates.find(|candidate| candidate.value == next_value);
    option.map(|option| option.value)
}

#[component]
fn FilterPill(
    label: &'static str,
    glyph: Glyph,
    options: &'static [FilterOption],
    value: Option<&'static str>,
    on_change: EventHandler<Option<&'static str>>,
) -> Element {
    let picked_label = label_of_option(options, value);
    let is_set = picked_label.is_some();
    let pill_label = pill_label_of(label, picked_label);
    let menu_value = value.unwrap_or(ANY);
    let variants = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&variants, trigger_tone_of(is_set)]);
    let change_value = move |next_value: String| {
        let picked = option_value_of(options, &next_value);
        on_change.call(picked);
    };
    let any_label = format!("Any {}", label.to_lowercase());
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                {filter_glyph_of(glyph)}
                AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                    Swap { swap_key: pill_label.clone(), kind: SwapKind::Label, "{pill_label}" }
                }
                ChevronDownIcon { class: "text-muted-foreground size-3.5" }
            }
            DropdownMenuContent { class: "w-48",
                DropdownMenuRadioGroup { value: menu_value, on_value_change: change_value,
                    DropdownMenuRadioItem { value: ANY, "{any_label}" }
                    for option in options.iter() {
                        DropdownMenuRadioItem { key: "{option.value}", value: option.value, "{option.label}" }
                    }
                }
            }
        }
    }
}

#[component]
fn RecentRow(
    search: RecentSearch,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_run: EventHandler<String>,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove “{}” from recent searches", search.text);
    let text = search.text.clone();
    let id = search.id.clone();
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "hover:bg-foreground/[0.03] flex h-9 items-center gap-1 rounded-md pr-1",
                button {
                    r#type: "button",
                    onclick: move |_| on_run.call(text.clone()),
                    class: RECENT_BUTTON,
                    HistoryIcon { class: "text-muted-foreground size-4 shrink-0" }
                    span { class: "truncate text-[13px]", "{search.text}" }
                    span { class: "text-muted-foreground shrink-0 text-xs", "{search.scope}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(id.clone()),
                    class: "text-muted-foreground",
                    XIcon {}
                }
            }
        }
    }
}

#[component]
fn SuggestionRow(suggestion: &'static Suggestion) -> Element {
    let gem_style = format!("--gem:{}", suggestion.color);
    rsx! {
        li {
            a { href: "#", class: SUGGESTION_LINK,
                span {
                    style: gem_style,
                    class: "gem-plate flex size-5 shrink-0 items-center justify-center rounded-[5px]",
                    {suggestion_glyph_of(suggestion.glyph)}
                }
                span { class: "flex min-w-0 flex-1 items-baseline gap-2",
                    span { class: "truncate text-[13px] font-medium", "{suggestion.label}" }
                    span { class: "text-muted-foreground truncate text-xs", "{suggestion.line}" }
                }
                ArrowUpRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

/// The searches kept, rows opening and collapsing, or a line when none is
/// left.
#[component]
fn RecentSection(
    recent: Signal<Vec<RecentSearch>>,
    motion: PresenceMotion,
    on_run: EventHandler<String>,
) -> Element {
    let mut recent = recent;
    let searches = recent();
    let has_recent = !searches.is_empty();
    let rows = use_presence_list(
        &searches,
        |search: &RecentSearch| search.id.clone(),
        PresenceMode::Sync,
    );
    let recent_rows = rows.rows();
    let empty = use_presence(!has_recent, motion);
    let remove_search = move |search_id: String| {
        let mut list = recent.write();
        list.retain(|search| search.id != search_id);
    };
    rsx! {
        section { aria_label: "Recent searches", class: "flex flex-col gap-1",
            div { class: "flex h-7 items-center gap-2",
                h3 { class: "text-muted-foreground text-xs font-medium", "Recent" }
                if has_recent {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| recent.set(Vec::new()),
                        class: "text-muted-foreground ml-auto",
                        "Clear all"
                    }
                }
            }
            ul { class: "-mx-2 flex flex-col",
                for row in recent_rows {
                    RecentRow {
                        key: "{row.key}",
                        search: row.item,
                        presence: row.presence,
                        motion,
                        on_run,
                        on_remove: remove_search,
                    }
                }
            }
            if empty.is_mounted() {
                p {
                    style: empty.style(),
                    "data-ndekoui-presence": empty.mark(),
                    onmounted: move |event| empty.on_mounted(event),
                    class: "text-muted-foreground text-[13px]",
                    "{EMPTY_LINE}"
                }
            }
        }
    }
}

#[component]
fn RecentSearchesContent() -> Element {
    let mut query = use_signal(String::new);
    let mut filters = use_signal(|| FIRST_FILTERS);
    let mut recent = use_signal(first_recent);
    let mut next_id = use_signal(|| FIRST_RECENT.len() + 1);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let typed_query = query();
    let typed = typed_query.trim().to_string();
    let has_query = !typed.is_empty();
    let current_filters = filters();
    let scope = scope_of(&current_filters);
    let lowered = typed.to_lowercase();
    let matching_recent = matching_of(&recent.read(), &lowered);
    let has_matching_recent = !matching_recent.is_empty();
    let shows_matching_recent = has_query && has_matching_recent;
    let search_line = format!("Search for “{typed}”");
    let count_label = recent_count_label_of(recent.read().len());
    let kept_text = lowered.clone();
    let kept_scope = scope.clone();
    let mut keep_search = move || {
        if !has_query {
            return;
        }
        let id = format!("recent-{}", next_id.peek());
        let kept = RecentSearch {
            id,
            text: kept_text.clone(),
            scope: kept_scope.clone(),
        };
        keep_first(&mut recent.write(), kept);
        *next_id.write() += 1;
        query.set(String::new());
    };
    let mut keep_on_enter = keep_search.clone();
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() == Key::Enter {
            event.prevent_default();
            keep_on_enter();
        }
    };
    let change_query = move |next_query: String| query.set(next_query);
    let run_search = move |text: String| query.set(text);
    rsx! {
        ModalHeader {
            ModalTitle { "Search" }
            ModalDescription { "Tasks, people and projects of the Lattice workspace" }
        }
        div { class: "flex flex-col gap-2",
            div { class: "relative",
                SearchIcon { class: SEARCH_GLYPH }
                Input {
                    r#type: "search",
                    value: "{query}",
                    placeholder: "Search tasks, people and projects",
                    aria_label: "Search the workspace",
                    on_value_change: change_query,
                    onkeydown: handle_key_down,
                    class: "pl-8",
                }
            }
            div { class: "flex flex-wrap items-center gap-1.5",
                for filter in FILTERS.iter() {
                    FilterPill {
                        key: "{filter.label}",
                        label: filter.label,
                        glyph: filter.glyph,
                        options: filter.options,
                        value: current_filters.value_of(filter.key),
                        on_change: move |next_value: Option<&'static str>| {
                            filters.write().set(filter.key, next_value);
                        },
                    }
                }
            }
        }
        if has_query {
            section { aria_label: "Search", class: "-mx-2 flex flex-col gap-0.5",
                button {
                    r#type: "button",
                    onclick: move |_| keep_search(),
                    class: KEEP_BUTTON,
                    SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
                    span { class: "truncate text-[13px]", "{search_line}" }
                    span { class: "text-muted-foreground shrink-0 text-xs", "{scope}" }
                }
                if shows_matching_recent {
                    ul { class: "flex flex-col",
                        for search in matching_recent {
                            li { key: "{search.id}",
                                div { class: "text-muted-foreground flex h-9 items-center gap-2.5 px-2 text-[13px]",
                                    HistoryIcon { class: "size-4 shrink-0" }
                                    span { class: "text-foreground truncate", "{search.text}" }
                                    span { class: "shrink-0 text-xs", "{search.scope}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !has_query {
            RecentSection { recent, motion: row_variants, on_run: run_search }
        }
        if !has_query {
            section { aria_label: "Suggested", class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground flex h-7 items-center text-xs font-medium",
                    "Suggested"
                }
                ul { class: "-mx-2 flex flex-col",
                    for suggestion in SUGGESTIONS.iter() {
                        SuggestionRow { key: "{suggestion.id}", suggestion }
                    }
                }
            }
        }
        div { class: "text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 text-xs",
            span { class: "flex items-center gap-1.5",
                Kbd { "Enter" }
                "to search and keep it in Recent"
            }
            span { class: "ml-auto", "{count_label}" }
        }
    }
}

fn recent_searches(_: ()) -> Element {
    rsx! {
        RecentSearchesContent {}
    }
}

/// A search with filter pills and the recent searches, kept with Enter and
/// removed one by one.
#[component]
pub fn Modal12() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open search",
            size: ModalSize::Md,
            content: recent_searches,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
