pub mod data;
pub mod results;
pub mod search;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, SearchIcon};
use ndekoui_dioxus::{cn, use_id};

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

/// Where the script below takes the id of the search field.
const FIELD_SLOT: &str = "__FIELD__";

/// A pick replaces the part of the page that held the focus: a keyboard, which leaves the control
/// it used focus-visible, goes back to the field. A script reads the focus, since Dioxus desktop
/// and mobile run Rust outside the page.
const RETURN_TO_FIELD: &str = r#"
if (document.activeElement?.matches(':focus-visible')) {
  document.getElementById(__FIELD__)?.focus();
}
"#;

/// Clicks the result whose id it receives, so Enter opens it as a press would.
const CLICK_OPTION: &str = r#"
const optionId = await dioxus.recv();
document.getElementById(optionId)?.click();
"#;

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

fn filter_class_of(filter: TypeFilter, pressed: Option<&str>) -> String {
    let press = filter_press_of(filter);
    let is_pressed = pressed == Some(press);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[FILTER_ITEM, pressed_look])
}

fn filter_count_of(matches: &[&'static IndexedPage], filter: TypeFilter) -> f64 {
    let count = count_of_type(matches, filter);
    count as f64
}

fn page_class_of(page: usize, pressed: Option<&str>) -> String {
    let press = format!("page-{page}");
    let is_pressed = pressed == Some(press.as_str());
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&["tabular-nums", pressed_look])
}

fn return_keyboard_to_field(field_id: &str) {
    let field_id = format!("{field_id:?}");
    let source = RETURN_TO_FIELD.replace(FIELD_SLOT, &field_id);
    let _ = document::eval(&source);
}

/// Opens the result Enter points at: the highlighted one, else the first.
fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    let script = document::eval(CLICK_OPTION);
    let _ = script.send(option_id);
}

/// Searches people often run, one press away.
#[component]
fn PopularSearches(
    on_pick: EventHandler<String>,
    #[props(default)] class: &'static str,
) -> Element {
    let list_class = cn(&["flex flex-wrap gap-2", class]);
    rsx! {
        ul { class: list_class,
            for query in POPULAR_SEARCHES.iter() {
                li { key: "{query}",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_pick.call(query.to_string()),
                        "{query}"
                    }
                }
            }
        }
    }
}

/// A docs search: results as you type with the words marked, counts per type of page, pages of
/// results, and a correction when a misspelled word finds nothing.
#[component]
pub fn Search01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let input_id = use_id();
    let list_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let matches = matches_of(&state.query);
    let results = results_in(&state);
    let shown_results = page_of_results(&state);
    let result_count = results.len();
    let match_count = matches.len();
    let page_count = page_count_of(result_count);
    let has_results = result_count > 0;
    let has_matches = match_count > 0;
    let is_nothing_found = has_words && !has_matches;
    let is_hidden_by_type = has_matches && !has_results;
    let mut correction = None;
    if is_nothing_found {
        correction = correction_of(&state.query);
    }
    let has_pages = page_count > 1;
    let pages = 1..=page_count;
    let active_id = active_id_of(&list_id, state.active_index, has_results);
    let result_line = spoken_of(result_count, has_words);
    let message = spoken_unless(is_autoplaying, &result_line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let count_value = result_count as f64;
    let results_word = results_word_of(result_count);
    let timing = timing_of(state.search_ms);
    let pressed_values = vec![value_of(state.filter).to_string()];
    let down_class = key_class_of(pressed == Some("key-down"));
    let escape_class = key_class_of(pressed == Some("key-escape"));
    let is_correction_pressed = pressed == Some("correction");
    let correction_look = pressed_quiet_of(is_correction_pressed);
    let correction_class = cn(&[CORRECTION, correction_look, FOCUS_RING]);
    let trimmed_query = state.query.trim().to_string();
    let hidden_line = hidden_line_of(state.filter, &state.query);
    let match_word = results_word_of(match_count);
    let current_page = state.page;
    let is_first_page = current_page == 1;
    let is_last_page = current_page == page_count;
    let previous_page = current_page.saturating_sub(1);
    let next_page = current_page + 1;
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let field_id = input_id.clone();
    let pick_search = use_callback(move |value: String| {
        return_keyboard_to_field(&field_id);
        session.act(SearchAction::Typed { value });
    });
    let shown_field_id = input_id.clone();
    let show_every_type = move |_| {
        return_keyboard_to_field(&shown_field_id);
        session.act(SearchAction::TypePicked {
            filter: TypeFilter::All,
        });
    };
    let pick_filter = move |values: Vec<String>| {
        let Some(filter) = filter_of(&values) else {
            return;
        };
        session.act(SearchAction::TypePicked { filter });
    };
    let opened_list = list_id.clone();
    let active_index = state.active_index;
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::ArrowDown {
            event.prevent_default();
            session.act(SearchAction::Moved { by: 1 });
            return;
        }
        if key == Key::ArrowUp {
            event.prevent_default();
            session.act(SearchAction::Moved { by: -1 });
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            session.act(SearchAction::Cleared);
            return;
        }
        let is_enter = key == Key::Enter;
        let opens = is_enter && has_results;
        if opens {
            event.prevent_default();
            open_active(&opened_list, active_index);
        }
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-3xl flex-col gap-5 px-4 py-6 @2xl:px-8 @2xl:py-10",
                    header { class: "flex min-h-8 items-center gap-2",
                        a { href: SITE.home_href, class: home_class,
                            CompanyMark { seed: SITE.name, size: CompanyMarkSize::Lg }
                            "{SITE.name}"
                        }
                        span { class: "text-muted-foreground text-sm", "Docs" }
                        span { class: "flex-1" }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                    }
                    div { class: "flex flex-col gap-3",
                        div { class: "relative",
                            label { r#for: input_id.clone(), class: "sr-only", "Search the docs" }
                            SearchIcon { class: FIELD_GLYPH }
                            Input {
                                id: input_id.clone(),
                                r#type: "search",
                                role: "combobox",
                                autocomplete: "off",
                                "spellcheck": "false",
                                aria_autocomplete: "list",
                                aria_expanded: "{has_results}",
                                aria_controls: list_id.clone(),
                                aria_activedescendant: active_id,
                                placeholder: "Search guides, endpoints and errors",
                                value: state.query.clone(),
                                on_value_change: move |value: String| session.act(SearchAction::Typed { value }),
                                onkeydown: handle_keys,
                                class: "h-12 rounded-xl ps-11 pe-4 md:text-sm",
                            }
                        }
                        div { class: "flex min-h-6 flex-wrap items-center gap-x-4 gap-y-2",
                            if has_words {
                                p { class: "text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums",
                                    MotionNumber {
                                        value: count_value,
                                        class: "text-foreground font-medium",
                                    }
                                    "{results_word} {timing}"
                                }
                            }
                            if !has_words {
                                p { class: "text-muted-foreground text-xs",
                                    "Search every guide, endpoint and changelog entry"
                                }
                            }
                            p {
                                aria_hidden: "true",
                                class: "text-muted-foreground ms-auto hidden items-center gap-1 text-xs @md:flex",
                                Kbd { class: down_class, "↓" }
                                Kbd { "Enter" }
                                Kbd { class: escape_class, "Esc" }
                            }
                        }
                    }
                    div { class: "relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0",
                        ToggleGroup {
                            aria_label: "Type of page",
                            value: pressed_values,
                            on_value_change: pick_filter,
                            travel: true,
                            indicator_class: THUMB,
                            class: "bg-foreground/[0.04] rounded-xl p-1",
                            for option in FILTERS.iter() {
                                ToggleGroupItem {
                                    key: "{option.value}",
                                    value: option.value,
                                    class: filter_class_of(option.filter, pressed),
                                    "{option.label}"
                                    MotionNumber {
                                        value: filter_count_of(&matches, option.filter),
                                        class: "text-muted-foreground",
                                    }
                                }
                            }
                        }
                    }
                    if has_results {
                        ResultList {
                            list_id: list_id.clone(),
                            results: shown_results,
                            words: words.clone(),
                            active_index: state.active_index,
                        }
                    }
                    if has_pages {
                        nav {
                            aria_label: "Pages of results",
                            class: "flex items-center justify-center gap-1",
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                aria_label: "Previous page",
                                disabled: is_first_page,
                                focusable_when_disabled: true,
                                onclick: move |_| {
                                    session
                                        .act(SearchAction::Paged {
                                            page: previous_page,
                                        })
                                },
                                ChevronLeftIcon {}
                            }
                            for page in pages {
                                Button {
                                    key: "{page}",
                                    r#type: "button",
                                    variant: page_variant_of(page == current_page),
                                    size: ButtonSize::Icon,
                                    aria_label: "Page {page}",
                                    aria_current: current_page_of(page == current_page),
                                    onclick: move |_| session.act(SearchAction::Paged { page }),
                                    class: page_class_of(page, pressed),
                                    "{page}"
                                }
                            }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                aria_label: "Next page",
                                disabled: is_last_page,
                                focusable_when_disabled: true,
                                onclick: move |_| {
                                    session
                                        .act(SearchAction::Paged {
                                            page: next_page,
                                        })
                                },
                                ChevronRightIcon {}
                            }
                        }
                    }
                    if is_nothing_found {
                        div { class: NOTHING_FOUND,
                            span { class: "keycap-3d flex size-10 items-center justify-center rounded-xl",
                                SearchIcon { class: "text-muted-foreground size-5" }
                            }
                            div { class: "flex flex-col gap-1",
                                p { class: "text-sm font-medium text-balance",
                                    "Nothing matches “{trimmed_query}”"
                                }
                                if let Some(correction) = correction {
                                    p { class: "text-muted-foreground text-[13px]",
                                        "Did you mean "
                                        button {
                                            r#type: "button",
                                            onclick: {
                                                let picked = correction.clone();
                                                move |_| pick_search.call(picked.clone())
                                            },
                                            class: correction_class,
                                            "{correction}"
                                        }
                                        "?"
                                    }
                                }
                            }
                            PopularSearches { on_pick: pick_search, class: "justify-center" }
                        }
                    }
                    if is_hidden_by_type {
                        div { class: HIDDEN_BY_TYPE,
                            p { class: "text-sm font-medium text-balance", "{hidden_line}" }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                onclick: show_every_type,
                                "Show all {match_count} {match_word}"
                            }
                        }
                    }
                    if !has_words {
                        div { class: "flex flex-col gap-3 pt-2",
                            p { class: "text-[13px] font-medium", "Popular searches" }
                            PopularSearches { on_pick: pick_search }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
