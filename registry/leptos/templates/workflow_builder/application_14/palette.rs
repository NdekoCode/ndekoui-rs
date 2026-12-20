use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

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
fn matched_text_of(text: &str, query: &str) -> AnyView {
    let Some((before, matched, after)) = match_parts_of(text, query) else {
        return text.to_string().into_any();
    };
    view! {
        {before}
        <mark class="bg-primary/15 text-foreground rounded-[3px]">{matched}</mark>
        {after}
    }
    .into_any()
}

fn entry_tile_of(entry: &PaletteEntry) -> AnyView {
    match entry {
        PaletteEntry::Models { model_id, .. } => {
            let model = model_of(*model_id);
            view! { <BrandTile brand=model.brand /> }.into_any()
        }
        PaletteEntry::Tools { tool_id, .. } => {
            let tool = tool_of(*tool_id);
            let mark = tool.mark;
            view! { <MarkTile mark=mark size=TileSize::Md /> }.into_any()
        }
        PaletteEntry::Logic { logic, .. } => {
            view! { <LogicTile logic=*logic size=TileSize::Md /> }.into_any()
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

fn entry_row_of(
    entry: PaletteEntry,
    query: Signal<String>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<PaletteEntry>,
) -> impl IntoView {
    let press_key = press_key_of(entry.id());
    let row_class = move || {
        let is_pressed = is_pressed_key(pressed.get(), &press_key);
        cn(&[ROW, pressed_quiet_of(is_pressed)])
    };
    let label = entry.label().to_string();
    let matched = move || query.with(|query| matched_text_of(&label, query));
    let hint = hint_of(&entry);
    let tile = entry_tile_of(&entry);
    let picked = StoredValue::new(entry);
    let pick = move |_: ev::MouseEvent| on_pick.run(picked.get_value());
    view! {
        <li>
            <button type="button" on:click=pick class=row_class>
                {tile}
                <span class="shrink-0 text-[13px] font-medium">
                    <span class="sr-only">"Add "</span>
                    {matched}
                </span>
                <span class="text-muted-foreground min-w-0 flex-1 truncate text-xs">{hint}</span>
                <PlusIcon class=PLUS />
            </button>
        </li>
    }
}

fn group_list_of(
    group: PaletteGroup,
    entries: Vec<PaletteEntry>,
    query: Signal<String>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<PaletteEntry>,
) -> AnyView {
    let title_id = use_id();
    let rows = entries
        .into_iter()
        .map(move |entry| entry_row_of(entry, query, pressed, on_pick));
    let rows = rows.collect_view();
    let labelled_by = title_id.clone();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col">
            <h3 id=title_id class="text-muted-foreground flex h-6 items-center px-1.5 text-xs font-medium">
                {group_word_of(group)}
            </h3>
            <ul class="flex flex-col">{rows}</ul>
        </section>
    }
    .into_any()
}

/// The list of a group, or None when the search left nothing in it.
fn group_view_of(
    group: PaletteGroup,
    found: &[PaletteEntry],
    query: Signal<String>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<PaletteEntry>,
) -> Option<AnyView> {
    let entries = entries_in(found, group);
    if entries.is_empty() {
        return None;
    }
    let list = group_list_of(group, entries, query, pressed, on_pick);
    Some(list)
}

/// The steps a flow can be made of, by group, with a search. Enter in the search adds the first
/// step it found; `placement` says where a picked step goes: "After Track the parcel".
#[component]
pub fn Palette(
    #[prop(into)] placement: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] on_pick: Callback<PaletteEntry>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let typed = Signal::derive(move || query.get());
    let found = Memo::new(move |_| query.with(|query| found_of(query)));
    let has_query = Signal::derive(move || query.with(|query| !query.is_empty()));
    let has_nothing = Signal::derive(move || found.with(Vec::is_empty));
    let clear = move || query.set(String::new());
    let change = Callback::new(move |value: String| query.set(value));
    let pick_first_from_keys = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_pick = is_enter && has_query.get_untracked();
        if !is_pick {
            return;
        }
        let first = found.with_untracked(|found| found.first().cloned());
        let Some(first) = first else {
            return;
        };
        event.prevent_default();
        on_pick.run(first);
    };
    let classes = move || {
        let caller = class.get().unwrap_or_default();
        cn(&["flex min-h-0 w-full flex-col gap-2", &caller])
    };
    let no_match_line = move || query.with(|query| format!("No step matches \"{}\"", query.trim()));
    let groups = move || {
        found.with(|found| {
            let lists = GROUPS
                .into_iter()
                .map(|group| group_view_of(group, found, typed, pressed, on_pick));
            lists.collect_view()
        })
    };
    view! {
        <div class=classes>
            <div class="flex flex-col px-1.5">
                <h2 class="text-[13px] font-semibold">"Add a step"</h2>
                <p class="text-muted-foreground truncate text-xs">{move || placement.get()}</p>
            </div>
            <div class="relative shrink-0">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2 top-1/2 size-3.5 -translate-y-1/2" />
                <Input
                    value=typed
                    on_value_change=change
                    class="ps-7 pe-8"
                    attr:r#type="search"
                    attr:aria-label="Search the steps"
                    attr:placeholder="Search steps"
                    on:keydown=pick_first_from_keys
                />
                <Show when=move || has_query.get()>
                    <button
                        type="button"
                        aria-label="Clear the search"
                        on:click=move |_| clear()
                        class=CLEAR
                    >
                        <XIcon class="size-3.5" />
                    </button>
                </Show>
            </div>
            <div class="relative -mx-1 flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-1 pb-1">
                {groups}
                <Show when=move || has_nothing.get()>
                    <div class="flex flex-col items-start gap-2 px-1.5 py-2">
                        <p class="text-muted-foreground text-[13px] break-words">{no_match_line}</p>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=move |_| clear()
                        >
                            "Clear the search"
                        </Button>
                    </div>
                </Show>
            </div>
        </div>
    }
}
