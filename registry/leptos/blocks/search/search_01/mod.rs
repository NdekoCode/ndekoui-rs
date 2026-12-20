pub mod data;
pub mod results;
pub mod search;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, SearchIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::data::{IndexedPage, POPULAR_SEARCHES, PageType, SITE};
use self::results::{ResultList, option_id_of};
use self::search::{TypeFilter, correction_of, count_of_type, matches_of, words_of};
use self::session::{
    LOOP_AFTER_MS, SearchAction, filter_press_of, initial, page_count_of, page_of_results, reducer,
    resting, results_in, script,
};

struct FilterOption {
    filter: TypeFilter,
    value: &'static str,
    label: &'static str,
}

const FILTERS: &[FilterOption] = &[
    FilterOption {
        filter: TypeFilter::All,
        value: "all",
        label: "All",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Guide),
        value: "guide",
        label: "Guides",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Api),
        value: "api",
        label: "API reference",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Changelog),
        value: "changelog",
        label: "Changelog",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Community),
        value: "community",
        label: "Community",
    },
];

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const KEY_MOTION: &str = "transition-[scale] duration-150";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const FILTER_ITEM: &str = "h-7 gap-1.5 rounded-lg px-2.5 text-xs";

const CORRECTION: &str = "text-primary-ink rounded-sm font-medium underline-offset-4 transition-[scale] duration-150 hover:underline";

const NOTHING_FOUND: &str = "bg-foreground/[0.025] flex flex-col items-center gap-4 rounded-2xl px-6 py-10 text-center transition-opacity duration-200 starting:opacity-0";

const HIDDEN_BY_TYPE: &str = "bg-foreground/[0.025] flex flex-col items-center gap-3 rounded-2xl px-6 py-10 text-center transition-opacity duration-200 starting:opacity-0";

const FIELD_GLYPH: &str = "text-muted-foreground pointer-events-none absolute start-4 top-1/2 size-[18px] -translate-y-1/2";

fn filter_of(values: &[String]) -> Option<TypeFilter> {
    let value = values.first()?;
    let filter = FILTERS.iter().find(|candidate| candidate.value == value);
    filter.map(|filter| filter.filter)
}

fn value_of(filter: TypeFilter) -> &'static str {
    let found = FILTERS.iter().find(|candidate| candidate.filter == filter);
    found.map(|option| option.value).unwrap_or_default()
}

fn results_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "result";
    }
    "results"
}

/// Below a millisecond the clock of the browser is too coarse to say more.
fn timing_of(search_ms: f64) -> String {
    if search_ms < 1.0 {
        return "in under 1 ms".to_string();
    }
    let rounded = search_ms.round();
    format!("in {rounded} ms")
}

fn spoken_of(count: usize, has_words: bool) -> String {
    if !has_words {
        return String::new();
    }
    if count == 0 {
        return "No results".to_string();
    }
    let word = results_word_of(count);
    format!("{count} {word}")
}

fn current_page_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn page_variant_of(is_current: bool) -> ButtonVariant {
    if is_current {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

fn active_id_of(list_id: &str, active_index: i32, has_results: bool) -> Option<String> {
    let has_active = active_index >= 0;
    let has_none = !has_active;
    let is_empty = !has_results;
    if is_empty || has_none {
        return None;
    }
    let option_id = option_id_of(list_id, active_index);
    Some(option_id)
}

fn type_noun_of(filter: TypeFilter) -> &'static str {
    match filter {
        TypeFilter::All => "page",
        TypeFilter::Of(PageType::Guide) => "guide",
        TypeFilter::Of(PageType::Api) => "API reference page",
        TypeFilter::Of(PageType::Changelog) => "changelog entry",
        TypeFilter::Of(PageType::Community) => "community thread",
    }
}

fn hidden_line_of(filter: TypeFilter, query: &str) -> String {
    let noun = type_noun_of(filter);
    let trimmed = query.trim();
    format!("No {noun} matches “{trimmed}”")
}

fn key_class_of(is_pressed: bool) -> String {
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[KEY_MOTION, pressed_look])
}

/// Whether the control was used from the keyboard, which leaves it focus-visible.
fn is_keyboard_press(event: &ev::MouseEvent) -> bool {
    let target = event.current_target();
    let control = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(control) = control else {
        return false;
    };
    let matched = control.matches(":focus-visible");
    matched.unwrap_or_default()
}

/// Opens the result Enter points at: the highlighted one, else the first.
fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    let option = document().get_element_by_id(&option_id);
    let link = option.and_then(|option| option.dyn_into::<HtmlElement>().ok());
    if let Some(link) = link {
        link.click();
    }
}

fn popular_search_of(
    query: &'static str,
    on_pick: Callback<(String, bool)>,
) -> impl IntoView + use<> {
    let pick = move |event: ev::MouseEvent| {
        let is_from_keyboard = is_keyboard_press(&event);
        on_pick.run((query.to_string(), is_from_keyboard));
    };
    view! {
        <li>
            <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=pick>
                {query}
            </Button>
        </li>
    }
}

/// Searches people often run, one press away.
#[component]
fn PopularSearches(
    on_pick: Callback<(String, bool)>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let list_class = cn(&["flex flex-wrap gap-2", class]);
    let items = POPULAR_SEARCHES
        .iter()
        .map(|query| popular_search_of(query, on_pick));
    let items = items.collect_view();
    view! { <ul class=list_class>{items}</ul> }
}

fn filter_item_of(
    option: &'static FilterOption,
    pressed: Signal<Option<&'static str>>,
    matches: Memo<Vec<&'static IndexedPage>>,
) -> impl IntoView + use<> {
    let class = Signal::derive(move || {
        let press = filter_press_of(option.filter);
        let is_pressed = pressed.get() == Some(press);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[FILTER_ITEM, pressed_look])
    });
    let count = Signal::derive(move || {
        let count = matches.with(|matches| count_of_type(matches, option.filter));
        count as f64
    });
    view! {
        <ToggleGroupItem value=option.value class=class>
            {option.label}
            <MotionNumber value=count class="text-muted-foreground" />
        </ToggleGroupItem>
    }
}

fn page_button_of(
    page: usize,
    current_page: Signal<usize>,
    pressed: Signal<Option<&'static str>>,
    act: Callback<SearchAction>,
) -> impl IntoView + use<> {
    let press = format!("page-{page}");
    let is_current = Signal::derive(move || current_page.get() == page);
    let variant = Signal::derive(move || page_variant_of(is_current.get()));
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press.as_str());
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["tabular-nums", pressed_look])
    });
    let label = format!("Page {page}");
    let current = move || current_page_of(is_current.get());
    view! {
        <Button
            r#type="button"
            variant=variant
            size=ButtonSize::Icon
            class=class
            on_click=move |_| act.run(SearchAction::Paged { page })
            attr:aria-label=label
            attr:aria-current=current
        >
            {page}
        </Button>
    }
}

fn correction_line_of(
    correction: String,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<(String, bool)>,
) -> impl IntoView + use<> {
    let picked = correction.clone();
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("correction");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[CORRECTION, pressed_look, FOCUS_RING])
    });
    let pick = move |event: ev::MouseEvent| {
        let is_from_keyboard = is_keyboard_press(&event);
        on_pick.run((picked.clone(), is_from_keyboard));
    };
    view! {
        <p class="text-muted-foreground text-[13px]">
            "Did you mean "
            <button type="button" on:click=pick class=class>
                {correction}
            </button>
            "?"
        </p>
    }
}

/// A docs search: results as you type with the words marked, counts per type of page, pages of
/// results, and a correction when a misspelled word finds nothing.
#[component]
pub fn Search01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let field = NodeRef::<leptos::html::Input>::new();
    let input_id = use_id();
    let label_for = input_id.clone();
    let list_id = StoredValue::new(use_id());
    let controls = list_id.get_value();
    use_kept_height(root);
    let query = Signal::derive(move || state.with(|state| state.query.clone()));
    let filter = Signal::derive(move || state.with(|state| state.filter));
    let current_page = Signal::derive(move || state.with(|state| state.page));
    let active_index = Signal::derive(move || state.with(|state| state.active_index));
    let search_ms = Signal::derive(move || state.with(|state| state.search_ms));
    let words = Memo::new(move |_| query.with(|query| words_of(query)));
    let has_words = Memo::new(move |_| words.with(|words| !words.is_empty()));
    let matches = Memo::new(move |_| query.with(|query| matches_of(query)));
    let results = Memo::new(move |_| state.with(results_in));
    let shown_results = Memo::new(move |_| state.with(page_of_results));
    let result_count = Memo::new(move |_| results.with(Vec::len));
    let match_count = Memo::new(move |_| matches.with(Vec::len));
    let page_count = Memo::new(move |_| page_count_of(result_count.get()));
    let has_results = Memo::new(move |_| result_count.get() > 0);
    let has_matches = Memo::new(move |_| match_count.get() > 0);
    let is_nothing_found = Memo::new(move |_| has_words.get() && !has_matches.get());
    let is_hidden_by_type = Memo::new(move |_| has_matches.get() && !has_results.get());
    let has_pages = Memo::new(move |_| page_count.get() > 1);
    let correction = Memo::new(move |_| {
        if !is_nothing_found.get() {
            return None;
        }
        query.with(|query| correction_of(query))
    });
    let active_id = move || {
        let index = active_index.get();
        let is_listed = has_results.get();
        list_id.with_value(|list_id| active_id_of(list_id, index, is_listed))
    };
    let is_expanded = move || has_results.get().to_string();
    let message = Signal::derive(move || {
        let result_line = spoken_of(result_count.get(), has_words.get());
        spoken_unless(is_autoplaying.get(), &result_line).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let count_value = Signal::derive(move || result_count.get() as f64);
    let count_words = move || {
        let word = results_word_of(result_count.get());
        let timing = timing_of(search_ms.get());
        format!("{word} {timing}")
    };
    let pressed_values = Signal::derive(move || {
        let value = value_of(filter.get());
        vec![value.to_string()]
    });
    let down_class = Signal::derive(move || key_class_of(pressed.get() == Some("key-down")));
    let escape_class = Signal::derive(move || key_class_of(pressed.get() == Some("key-escape")));
    let is_first_page = Signal::derive(move || current_page.get() == 1);
    let is_last_page = Signal::derive(move || current_page.get() == page_count.get());
    let nothing_line = move || {
        let trimmed = query.with(|query| query.trim().to_string());
        format!("Nothing matches “{trimmed}”")
    };
    let hidden_line = move || query.with(|query| hidden_line_of(filter.get(), query));
    let show_all_label = move || {
        let count = match_count.get();
        let word = results_word_of(count);
        format!("Show all {count} {word}")
    };
    let return_keyboard_to_field = move |is_from_keyboard: bool| {
        if !is_from_keyboard {
            return;
        }
        let Some(input) = field.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    // A pick replaces the part of the page that held the focus: a keyboard goes back to the field.
    let pick_search = Callback::new(move |(value, is_from_keyboard): (String, bool)| {
        act.run(SearchAction::Typed { value });
        return_keyboard_to_field(is_from_keyboard);
    });
    let show_every_type = move |event: ev::MouseEvent| {
        let is_from_keyboard = is_keyboard_press(&event);
        act.run(SearchAction::TypePicked {
            filter: TypeFilter::All,
        });
        return_keyboard_to_field(is_from_keyboard);
    };
    let pick_filter = move |values: Vec<String>| {
        let Some(filter) = filter_of(&values) else {
            return;
        };
        act.run(SearchAction::TypePicked { filter });
    };
    let search = move |value: String| act.run(SearchAction::Typed { value });
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "ArrowDown" {
            event.prevent_default();
            act.run(SearchAction::Moved { by: 1 });
            return;
        }
        if key == "ArrowUp" {
            event.prevent_default();
            act.run(SearchAction::Moved { by: -1 });
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            act.run(SearchAction::Cleared);
            return;
        }
        let is_enter = key == "Enter";
        let opens = is_enter && has_results.get_untracked();
        if opens {
            event.prevent_default();
            let index = active_index.get_untracked();
            list_id.with_value(|list_id| open_active(list_id, index));
        }
    };
    let show_previous = move |_: ev::MouseEvent| {
        let page = current_page.get_untracked();
        let previous = page.saturating_sub(1);
        act.run(SearchAction::Paged { page: previous });
    };
    let show_next = move |_: ev::MouseEvent| {
        let page = current_page.get_untracked();
        let next = page + 1;
        act.run(SearchAction::Paged { page: next });
    };
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let filter_items = move || {
        let items = FILTERS
            .iter()
            .map(|option| filter_item_of(option, pressed, matches));
        items.collect_view()
    };
    let page_buttons = move || {
        let count = page_count.get();
        let pages = (1..=count).map(|page| page_button_of(page, current_page, pressed, act));
        pages.collect_view()
    };
    let correction_line = move || {
        let correction = correction.get()?;
        let line = correction_line_of(correction, pressed, pick_search);
        Some(line)
    };
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex min-h-8 items-center gap-2">
            <a href=SITE.home_href class=home_class>
                <CompanyMark seed=SITE.name.to_string() size=CompanyMarkSize::Lg />
                {SITE.name}
            </a>
            <span class="text-muted-foreground text-sm">"Docs"</span>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
        </header>
    }
    .into_any();
    let search_field = view! {
        <div class="flex flex-col gap-3">
            <div class="relative">
                <label for=label_for class="sr-only">
                    "Search the docs"
                </label>
                <SearchIcon class=FIELD_GLYPH />
                <Input
                    node_ref=field
                    id=input_id
                    attr:r#type="search"
                    attr:role="combobox"
                    attr:autocomplete="off"
                    attr:spellcheck="false"
                    attr:aria-autocomplete="list"
                    attr:aria-expanded=is_expanded
                    attr:aria-controls=controls
                    attr:aria-activedescendant=active_id
                    attr:placeholder="Search guides, endpoints and errors"
                    value=query
                    on_value_change=search
                    on:keydown=handle_keys
                    class="h-12 rounded-xl ps-11 pe-4 md:text-sm"
                />
            </div>
            <div class="flex min-h-6 flex-wrap items-center gap-x-4 gap-y-2">
                <Show when=move || has_words.get()>
                    <p class="text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums">
                        <MotionNumber value=count_value class="text-foreground font-medium" />
                        {count_words}
                    </p>
                </Show>
                <Show when=move || !has_words.get()>
                    <p class="text-muted-foreground text-xs">
                        "Search every guide, endpoint and changelog entry"
                    </p>
                </Show>
                <p
                    aria-hidden="true"
                    class="text-muted-foreground ms-auto hidden items-center gap-1 text-xs @md:flex"
                >
                    <Kbd class=down_class>"↓"</Kbd>
                    <Kbd>"Enter"</Kbd>
                    <Kbd class=escape_class>"Esc"</Kbd>
                </p>
            </div>
        </div>
    }
    .into_any();
    let filters = view! {
        <div class="relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0">
            <ToggleGroup
                attr:aria-label="Type of page"
                value=pressed_values
                on_value_change=pick_filter
                travel=true
                indicator_class=THUMB
                class="bg-foreground/[0.04] rounded-xl p-1"
            >
                {filter_items}
            </ToggleGroup>
        </div>
    }
    .into_any();
    let result_list = view! {
        <Show when=move || has_results.get()>
            <ResultList
                list_id=list_id
                results=shown_results
                words=words
                active_index=active_index
            />
        </Show>
    }
    .into_any();
    let pagination = view! {
        <Show when=move || has_pages.get()>
            <nav aria-label="Pages of results" class="flex items-center justify-center gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    disabled=is_first_page
                    focusable_when_disabled=true
                    on_click=show_previous
                    attr:aria-label="Previous page"
                >
                    <ChevronLeftIcon />
                </Button>
                {page_buttons}
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    disabled=is_last_page
                    focusable_when_disabled=true
                    on_click=show_next
                    attr:aria-label="Next page"
                >
                    <ChevronRightIcon />
                </Button>
            </nav>
        </Show>
    }
    .into_any();
    let nothing_found = view! {
        <Show when=move || is_nothing_found.get()>
            <div class=NOTHING_FOUND>
                <span class="keycap-3d flex size-10 items-center justify-center rounded-xl">
                    <SearchIcon class="text-muted-foreground size-5" />
                </span>
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-medium text-balance">{nothing_line}</p>
                    {correction_line}
                </div>
                <PopularSearches on_pick=pick_search class="justify-center" />
            </div>
        </Show>
    }
    .into_any();
    let hidden_by_type = view! {
        <Show when=move || is_hidden_by_type.get()>
            <div class=HIDDEN_BY_TYPE>
                <p class="text-sm font-medium text-balance">{hidden_line}</p>
                <Button r#type="button" variant=ButtonVariant::Outline on_click=show_every_type>
                    {show_all_label}
                </Button>
            </div>
        </Show>
    }
    .into_any();
    let popular = view! {
        <Show when=move || !has_words.get()>
            <div class="flex flex-col gap-3 pt-2">
                <p class="text-[13px] font-medium">"Popular searches"</p>
                <PopularSearches on_pick=pick_search />
            </div>
        </Show>
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6 @2xl:px-8 @2xl:py-10">
                    {header}
                    {search_field}
                    {filters}
                    {result_list}
                    {pagination}
                    {nothing_found}
                    {hidden_by_type}
                    {popular}
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
