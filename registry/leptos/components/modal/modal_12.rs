use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowUpRightIcon, ChevronDownIcon, CircleDashedIcon, FolderIcon, HistoryIcon, LayersIcon,
    SearchIcon, UserIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, row_variants_of};
use super::parts::swap::Swap;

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

fn filter_glyph_of(glyph: Glyph) -> AnyView {
    match glyph {
        Glyph::CircleDashed => view! { <CircleDashedIcon /> }.into_any(),
        Glyph::User => view! { <UserIcon /> }.into_any(),
        Glyph::Folder => view! { <FolderIcon /> }.into_any(),
        Glyph::Layers => view! { <LayersIcon /> }.into_any(),
    }
}

fn suggestion_glyph_of(glyph: Glyph) -> AnyView {
    match glyph {
        Glyph::CircleDashed => {
            view! { <CircleDashedIcon class="size-3" stroke_width=2.25 /> }.into_any()
        }
        Glyph::User => view! { <UserIcon class="size-3" stroke_width=2.25 /> }.into_any(),
        Glyph::Folder => view! { <FolderIcon class="size-3" stroke_width=2.25 /> }.into_any(),
        Glyph::Layers => view! { <LayersIcon class="size-3" stroke_width=2.25 /> }.into_any(),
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
    #[prop(into)] value: Signal<Option<&'static str>>,
    #[prop(into)] on_change: Callback<Option<&'static str>>,
) -> impl IntoView {
    let picked_label = Signal::derive(move || label_of_option(options, value.get()));
    let pill_label = Signal::derive(move || pill_label_of(label, picked_label.get()));
    let menu_value = Signal::derive(move || {
        let picked = value.get();
        picked.unwrap_or(ANY).to_string()
    });
    let trigger_class = Signal::derive(move || {
        let is_set = picked_label.get().is_some();
        let variants = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        cn(&[&variants, trigger_tone_of(is_set)])
    });
    let change_value = move |next_value: String| {
        let picked = option_value_of(options, &next_value);
        on_change.run(picked);
    };
    let any_label = StoredValue::new(format!("Any {}", label.to_lowercase()));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                {filter_glyph_of(glyph)}
                <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                    <Swap swap_key=pill_label kind=SwapKind::Label>
                        {move || pill_label.get()}
                    </Swap>
                </AnimatedSize>
                <ChevronDownIcon class="text-muted-foreground size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-48">
                <DropdownMenuRadioGroup value=menu_value on_value_change=change_value>
                    <DropdownMenuRadioItem value=ANY>{any_label.get_value()}</DropdownMenuRadioItem>
                    <For each=move || options.iter() key=|option| option.value let:option>
                        <DropdownMenuRadioItem value=option.value>{option.label}</DropdownMenuRadioItem>
                    </For>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn filter_pill_of(filter: &'static Filter, filters: RwSignal<Filters>) -> impl IntoView {
    let key = filter.key;
    let value = Signal::derive(move || filters.with(|current| current.value_of(key)));
    let change_this_filter = move |next_value: Option<&'static str>| {
        filters.update(|current| current.set(key, next_value));
    };
    view! {
        <FilterPill
            label=filter.label
            glyph=filter.glyph
            options=filter.options
            value=value
            on_change=change_this_filter
        />
    }
}

#[component]
fn RecentRow(
    search: RecentSearch,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_run: Callback<String>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove “{}” from recent searches", search.text);
    let text = search.text.clone();
    let id = search.id.clone();
    let run_search = move |_| on_run.run(text.clone());
    let remove = move |_| on_remove.run(id.clone());
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="hover:bg-foreground/[0.03] flex h-9 items-center gap-1 rounded-md pr-1">
                <button type="button" on:click=run_search class=RECENT_BUTTON>
                    <HistoryIcon class="text-muted-foreground size-4 shrink-0" />
                    <span class="truncate text-[13px]">{search.text}</span>
                    <span class="text-muted-foreground shrink-0 text-xs">{search.scope}</span>
                </button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=remove_label
                    on_click=remove
                    class="text-muted-foreground"
                >
                    <XIcon />
                </Button>
            </div>
        </li>
    }
}

#[component]
fn SuggestionRow(suggestion: &'static Suggestion) -> impl IntoView {
    let gem_style = format!("--gem:{}", suggestion.color);
    view! {
        <li>
            <a href="#" class=SUGGESTION_LINK>
                <span
                    style=gem_style
                    class="gem-plate flex size-5 shrink-0 items-center justify-center rounded-[5px]"
                >
                    {suggestion_glyph_of(suggestion.glyph)}
                </span>
                <span class="flex min-w-0 flex-1 items-baseline gap-2">
                    <span class="truncate text-[13px] font-medium">{suggestion.label}</span>
                    <span class="text-muted-foreground truncate text-xs">{suggestion.line}</span>
                </span>
                <ArrowUpRightIcon class="text-muted-foreground size-4 shrink-0" />
            </a>
        </li>
    }
}

/// The searches kept, rows opening and collapsing, or a line when none is
/// left.
#[component]
fn RecentSection(
    recent: RwSignal<Vec<RecentSearch>>,
    motion: Signal<PresenceMotion>,
    on_run: Callback<String>,
) -> impl IntoView {
    let has_recent = Signal::derive(move || recent.with(|searches| !searches.is_empty()));
    let is_empty = Signal::derive(move || !has_recent.get());
    let rows = use_presence_list(
        recent,
        |search: &RecentSearch| search.id.clone(),
        PresenceMode::Sync,
    );
    let empty = use_presence(is_empty, motion);
    let remove_search = Callback::new(move |search_id: String| {
        recent.update(|searches| searches.retain(|search| search.id != search_id));
    });
    let clear_recent = move |_| recent.set(Vec::new());
    view! {
        <section aria-label="Recent searches" class="flex flex-col gap-1">
            <div class="flex h-7 items-center gap-2">
                <h3 class="text-muted-foreground text-xs font-medium">"Recent"</h3>
                <Show when=move || has_recent.get()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=clear_recent
                        class="text-muted-foreground ml-auto"
                    >
                        "Clear all"
                    </Button>
                </Show>
            </div>
            <ul class="-mx-2 flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <RecentRow
                        search=row.item
                        presence=row.presence
                        motion=motion
                        on_run=on_run
                        on_remove=remove_search
                    />
                </For>
            </ul>
            <Show when=move || empty.is_mounted()>
                <p
                    style=move || empty.style()
                    node_ref=empty.node()
                    class="text-muted-foreground text-[13px]"
                >
                    {EMPTY_LINE}
                </p>
            </Show>
        </section>
    }
}

#[component]
fn RecentSearchesContent() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let filters = RwSignal::new(FIRST_FILTERS);
    let recent = RwSignal::new(first_recent());
    let next_id = RwSignal::new(FIRST_RECENT.len() + 1);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let typed = Memo::new(move |_| query.with(|text| text.trim().to_string()));
    let has_query = Signal::derive(move || typed.with(|text| !text.is_empty()));
    let scope = Memo::new(move |_| filters.with(scope_of));
    let matching_recent = Memo::new(move |_| {
        let lowered = typed.with(|text| text.to_lowercase());
        recent.with(|searches| matching_of(searches, &lowered))
    });
    let shows_matching_recent = move || {
        let has_matching_recent = matching_recent.with(|searches| !searches.is_empty());
        has_query.get() && has_matching_recent
    };
    let has_no_query = move || !has_query.get();
    let value = Signal::derive(move || query.get());
    let search_line = move || typed.with(|text| format!("Search for “{text}”"));
    let count_label = move || recent.with(|searches| recent_count_label_of(searches.len()));
    let change_query = move |next_query: String| query.set(next_query);
    let keep_search = move || {
        if !has_query.get_untracked() {
            return;
        }
        let text = typed.with_untracked(|text| text.to_lowercase());
        let id = format!("recent-{}", next_id.get_untracked());
        let kept = RecentSearch {
            id,
            text,
            scope: scope.get_untracked(),
        };
        recent.update(|searches| keep_first(searches, kept));
        next_id.update(|id| *id += 1);
        query.set(String::new());
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
            keep_search();
        }
    };
    let keep_on_click = move |_| keep_search();
    let run_search = Callback::new(move |text: String| query.set(text));
    view! {
        <ModalHeader>
            <ModalTitle>"Search"</ModalTitle>
            <ModalDescription>"Tasks, people and projects of the Lattice workspace"</ModalDescription>
        </ModalHeader>
        <div class="flex flex-col gap-2">
            <div class="relative">
                <SearchIcon class=SEARCH_GLYPH />
                <Input
                    attr:r#type="search"
                    value=value
                    attr:placeholder="Search tasks, people and projects"
                    attr:aria-label="Search the workspace"
                    on_value_change=change_query
                    on:keydown=handle_key_down
                    class="pl-8"
                />
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
                <For each=move || FILTERS.iter() key=|filter| filter.key let:filter>
                    {filter_pill_of(filter, filters)}
                </For>
            </div>
        </div>
        <Show when=move || has_query.get()>
            <section aria-label="Search" class="-mx-2 flex flex-col gap-0.5">
                <button type="button" on:click=keep_on_click class=KEEP_BUTTON>
                    <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                    <span class="truncate text-[13px]">{search_line}</span>
                    <span class="text-muted-foreground shrink-0 text-xs">{move || scope.get()}</span>
                </button>
                <Show when=shows_matching_recent>
                    <ul class="flex flex-col">
                        <For
                            each=move || matching_recent.get()
                            key=|search| search.id.clone()
                            let:search
                        >
                            <li>
                                <div class="text-muted-foreground flex h-9 items-center gap-2.5 px-2 text-[13px]">
                                    <HistoryIcon class="size-4 shrink-0" />
                                    <span class="text-foreground truncate">{search.text}</span>
                                    <span class="shrink-0 text-xs">{search.scope}</span>
                                </div>
                            </li>
                        </For>
                    </ul>
                </Show>
            </section>
        </Show>
        <Show when=has_no_query>
            <RecentSection recent=recent motion=row_variants on_run=run_search />
        </Show>
        <Show when=has_no_query>
            <section aria-label="Suggested" class="flex flex-col gap-1">
                <h3 class="text-muted-foreground flex h-7 items-center text-xs font-medium">
                    "Suggested"
                </h3>
                <ul class="-mx-2 flex flex-col">
                    <For each=move || SUGGESTIONS.iter() key=|suggestion| suggestion.id let:suggestion>
                        <SuggestionRow suggestion=suggestion />
                    </For>
                </ul>
            </section>
        </Show>
        <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 text-xs">
            <span class="flex items-center gap-1.5">
                <Kbd>"Enter"</Kbd>
                "to search and keep it in Recent"
            </span>
            <span class="ml-auto">{count_label}</span>
        </div>
    }
}

/// A search with filter pills and the recent searches, kept with Enter and
/// removed one by one.
#[component]
pub fn Modal12() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open search" size=ModalSize::Md>
            <RecentSearchesContent />
        </ModalPreview>
    }
}
