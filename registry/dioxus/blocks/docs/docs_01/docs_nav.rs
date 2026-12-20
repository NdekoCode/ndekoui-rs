use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{DOCS, NAV, NavItem, NavSection};
use super::matching::{MarkedPart, items_matching, marked_parts_of, words_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "bg-primary/15 text-foreground rounded-[3px]";

const LINK: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground block rounded-md px-2 py-1.5 text-[13px] transition-colors duration-100";

const CURRENT_LINK: &str = "bg-foreground/[0.06] text-foreground";

const CLEAR: &str = "text-muted-foreground absolute end-1 top-1/2 size-6 -translate-y-1/2";

const EVERY_PAGE: &str =
    "text-primary-ink rounded-sm text-xs font-medium underline-offset-4 hover:underline";

/// Focuses the field it is given the id of.
const FOCUS_FIELD: &str = r#"
const id = await dioxus.recv();
document.getElementById(id)?.focus();
"#;

/// Reads at once, before the list changes, whether the keyboard pressed the focused control, then
/// takes the field's id and focuses that field when it did.
const FOCUS_FIELD_FROM_KEYBOARD: &str = r#"
const isFromKeyboard = document.activeElement?.matches(":focus-visible") ?? false;
const id = await dioxus.recv();
if (isFromKeyboard) {
  document.getElementById(id)?.focus();
}
"#;

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn current_look_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_LINK;
    }
    ""
}

fn run_on_field(script: &'static str, field_id: String) {
    let running = document::eval(script);
    let _ = running.send(field_id);
}

fn part_of(part: MarkedPart) -> Element {
    if part.is_match {
        return rsx! {
            mark { class: MARK, "{part.text}" }
        };
    }
    rsx! {
        span { "{part.text}" }
    }
}

/// The title with each searched word marked.
#[component]
fn Marked(text: &'static str, words: Vec<String>) -> Element {
    let parts = marked_parts_of(text, &words);
    rsx! {
        for part in parts {
            {part_of(part)}
        }
    }
}

fn has_match(section: &NavSection, words: &[String]) -> bool {
    let items = items_matching(section.items, words);
    !items.is_empty()
}

fn shown_sections_of(words: &[String]) -> Vec<&'static NavSection> {
    let shown = NAV.iter().filter(|section| has_match(section, words));
    shown.collect()
}

fn link_of(item: &'static NavItem, words: &[String], on_pick: Option<EventHandler<()>>) -> Element {
    let is_current = item.id == DOCS.current_id;
    let current_look = current_look_of(is_current);
    let class = cn(&[LINK, current_look, FOCUS_RING]);
    let words = words.to_vec();
    let pick = move |_: MouseEvent| {
        if let Some(on_pick) = on_pick {
            on_pick.call(());
        }
    };
    rsx! {
        li { key: "{item.id}",
            a {
                href: item.href,
                aria_current: current_of(is_current),
                onclick: pick,
                class,
                Marked { text: item.title, words }
            }
        }
    }
}

fn group_of(
    group: &'static NavSection,
    words: &[String],
    base_id: &str,
    on_pick: Option<EventHandler<()>>,
) -> Element {
    let title_id = format!("{base_id}-{}", group.id);
    let items = items_matching(group.items, words);
    let count = items.len() as f64;
    rsx! {
        section {
            key: "{group.id}",
            aria_labelledby: title_id.clone(),
            class: "flex flex-col gap-1",
            h3 { class: "text-muted-foreground flex items-center justify-between gap-2 px-2 text-xs font-medium",
                span { id: title_id, "{group.title}" }
                MotionNumber { value: count, class: "tabular-nums" }
            }
            ul { class: "flex flex-col",
                for item in items {
                    {link_of(item, words, on_pick)}
                }
            }
        }
    }
}

/// The pages of the docs by section, with a search that keeps the pages whose title holds every
/// typed word.
#[component]
pub fn DocsNav(
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    /// Called when a page is picked, so a sheet that holds the list can close.
    on_pick: Option<EventHandler<()>>,
) -> Element {
    let search_id = use_id();
    let base_id = use_id();
    let words = words_of(&query);
    let is_searching = !words.is_empty();
    let has_query = !query.is_empty();
    let shown = shown_sections_of(&words);
    let has_none = shown.is_empty();
    let is_empty = is_searching && has_none;
    let typed = query.trim().to_string();
    let is_clear_pressed = pressed == Some("nav-clear");
    let clear_look = pressed_quiet_of(is_clear_pressed);
    let clear_class = cn(&[CLEAR, clear_look]);
    let every_page_class = cn(&[EVERY_PAGE, FOCUS_RING]);
    let clear_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let clears = is_escape && has_query;
        if !clears {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        on_search.call(String::new());
    };
    // The clear control leaves with the search it cleared, so its field takes the focus back.
    let cleared_field = search_id.clone();
    let clear_search = move |_: MouseEvent| {
        on_search.call(String::new());
        run_on_field(FOCUS_FIELD, cleared_field.clone());
    };
    // The empty state leaves with the search too: a keyboard goes back to the field.
    let emptied_field = search_id.clone();
    let show_every_page = move |_: MouseEvent| {
        run_on_field(FOCUS_FIELD_FROM_KEYBOARD, emptied_field.clone());
        on_search.call(String::new());
    };
    rsx! {
        nav { aria_label: "Documentation", class: "flex flex-col gap-5",
            div { class: "relative",
                label { r#for: search_id.clone(), class: "sr-only", "Search the docs" }
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                Input {
                    id: search_id.clone(),
                    r#type: "search",
                    autocomplete: "off",
                    "spellcheck": "false",
                    placeholder: "Search the docs",
                    value: query.clone(),
                    on_value_change: move |value: String| on_search.call(value),
                    onkeydown: clear_on_escape,
                    class: "ps-8 pe-8",
                }
                if has_query {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Clear the search",
                        onclick: clear_search,
                        class: clear_class,
                        XIcon { class: "size-3.5" }
                    }
                }
            }
            for group in shown {
                {group_of(group, &words, &base_id, on_pick)}
            }
            if is_empty {
                div { class: "flex flex-col items-start gap-2 px-2",
                    p { class: "text-muted-foreground text-[13px] text-pretty",
                        "No page title holds “{typed}”."
                    }
                    button {
                        r#type: "button",
                        onclick: show_every_page,
                        class: every_page_class,
                        "Show every page"
                    }
                }
            }
        }
    }
}
