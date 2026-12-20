use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, SearchIcon};
use ndekoui_dioxus::motion::{
    PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::data::{Article, CATEGORIES, SITE};
use super::matching::{marked_parts_of, words_of};

const LIST_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.97),
    ..Target::NONE
};

const LIST_FADED: Target = Target {
    opacity: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_ARRIVE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const LIST_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const KEY_MOTION: &str = "transition-[scale] duration-150";

const LIST: &str =
    "surface-raised absolute inset-x-0 top-full z-20 mt-2 flex origin-top flex-col rounded-xl p-1";

const OPTION: &str = "relative isolate flex min-h-11 flex-col justify-center gap-0.5 rounded-lg px-3 py-1.5 outline-none";

const ALL_RESULTS: &str =
    "text-primary-ink inline-flex items-center gap-1 rounded-sm text-xs font-medium";

const NO_MATCH: &str =
    "No article mentions these words yet. Try another word, or write to us below.";

/// Sends a message for each press that starts outside the search, until it hears back. The
/// field's id comes first: the search is the field's parent. A script listens, since Dioxus
/// desktop and mobile run Rust outside the webview.
const FOLLOW_OUTSIDE_PRESS: &str = r#"
const fieldId = await dioxus.recv();
const closeFromOutside = (event) => {
  const wrapper = document.getElementById(fieldId)?.parentElement;
  const target = event.target;
  const isInside = target instanceof Node && wrapper?.contains(target);
  if (!isInside) {
    dioxus.send(true);
  }
};
document.addEventListener("pointerdown", closeFromOutside);
await dioxus.recv();
document.removeEventListener("pointerdown", closeFromOutside);
"#;

/// Clicks the option whose id it receives.
const CLICK_OPTION: &str = r#"
const optionId = await dioxus.recv();
document.getElementById(optionId)?.click();
"#;

/// Sends whether the focus stays inside the search once it has moved, as React reads the
/// `relatedTarget` of the blur. It takes the field's id: the search is the field's parent.
const FOCUS_STAYS_INSIDE: &str = r#"
const fieldId = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, 0));
const wrapper = document.getElementById(fieldId)?.parentElement;
const staysInside = wrapper?.contains(document.activeElement) ?? false;
dioxus.send(staysInside);
"#;

fn list_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return LIST_FADED;
    }
    LIST_HIDDEN
}

fn list_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = list_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: LIST_SHOWN,
        exit: start,
        transition: LIST_ARRIVE,
        delay: 0.0,
        exit_transition: LIST_LEAVE,
        exit_delay: 0.0,
    }
}

fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

fn active_id_of(list_id: &str, active_index: i32, is_listed: bool) -> Option<String> {
    let has_active = active_index >= 0;
    let is_hidden = !is_listed;
    let has_none = !has_active;
    if is_hidden || has_none {
        return None;
    }
    let option_id = option_id_of(list_id, active_index);
    Some(option_id)
}

/// The title of the topic an article sits in.
pub fn category_title_of(article: &Article) -> &'static str {
    let category = CATEGORIES
        .iter()
        .find(|candidate| candidate.id == article.category);
    let Some(category) = category else {
        return "";
    };
    category.title
}

fn all_results_line_of(count: usize, query: &str) -> String {
    let trimmed = query.trim();
    if count == 1 {
        return format!("See the 1 result for “{trimmed}”");
    }
    format!("See all {count} results for “{trimmed}”")
}

fn key_class_of(is_pressed: bool) -> String {
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[KEY_MOTION, pressed_look])
}

/// Opens the suggestion Enter points at: the highlighted one, else the first.
fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    let script = document::eval(CLICK_OPTION);
    let _ = script.send(option_id);
}

/// Starts listening for presses outside the search.
fn follow_outside_press(field_id: String, on_close: EventHandler<()>) -> Eval {
    let running = document::eval(FOLLOW_OUTSIDE_PRESS);
    let _ = running.send(field_id);
    spawn(close_on_outside_press(running, on_close));
    running
}

/// Closes the suggestions at each press outside the script sends.
async fn close_on_outside_press(mut script: Eval, on_close: EventHandler<()>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        on_close.call(());
    }
}

/// Tells the script to stop listening.
fn stop_listening(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// Closes the suggestions once the focus has left the search.
async fn close_when_left(field_id: String, on_close: EventHandler<()>) {
    let mut script = document::eval(FOCUS_STAYS_INSIDE);
    let _ = script.send(field_id);
    let received = script.recv::<bool>().await;
    let stays_inside = received.unwrap_or(false);
    if !stays_inside {
        on_close.call(());
    }
}

#[component]
fn MarkedTitle(title: &'static str, words: Vec<String>) -> Element {
    let parts = marked_parts_of(title, &words);
    rsx! {
        span { class: "min-w-0 truncate",
            for part in parts {
                if part.is_match {
                    mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{part.text}" }
                } else {
                    span { "{part.text}" }
                }
            }
        }
    }
}

/// The highlight behind the active suggestion, travelling to the next one as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: "bg-foreground/[0.06] absolute inset-0 -z-10 rounded-lg",
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

#[component]
fn SuggestionRow(
    article: &'static Article,
    index: i32,
    active_index: i32,
    words: Vec<String>,
    list_id: String,
    travel: TravelGroup,
    travel_transition: Transition,
) -> Element {
    let is_active = index == active_index;
    let option_id = option_id_of(&list_id, index);
    let category_title = category_title_of(article);
    rsx! {
        li { role: "none",
            a {
                id: option_id,
                role: "option",
                aria_selected: "{is_active}",
                href: article.href,
                tabindex: "-1",
                onmousedown: move |event: MouseEvent| event.prevent_default(),
                class: OPTION,
                if is_active {
                    Highlight { travel, transition: travel_transition }
                }
                span { class: "flex items-center gap-2 text-[13px] font-medium",
                    MarkedTitle { title: article.title, words }
                }
                span { class: "text-muted-foreground text-xs", "{category_title}" }
            }
        }
    }
}

/// The search of the help center: suggestions as you type, the typed words marked, the arrows
/// walking them, Enter opening one and a link to every result.
#[component]
pub fn HelpSearch(
    query: String,
    is_open: bool,
    active_index: i32,
    suggestions: Vec<&'static Article>,
    /// All the articles that match, of which the first few are suggested.
    match_count: usize,
    pressed: Option<&'static str>,
    /// While the demonstration plays, the suggestions show without the focus and a click
    /// elsewhere leaves them be.
    is_demonstrating: bool,
    on_type: EventHandler<String>,
    on_focus: EventHandler<()>,
    on_move: EventHandler<i32>,
    on_escape: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let input_id = use_id();
    let list_id = use_id();
    let words = words_of(&query);
    let has_words = !words.is_empty();
    let is_shown = is_open && has_words;
    let has_suggestions = !suggestions.is_empty();
    let is_listed = is_shown && has_suggestions;
    let active_id = active_id_of(&list_id, active_index, is_listed);
    let listens_outside = is_shown && !is_demonstrating;
    let presence = use_presence(is_shown, list_motion_of(should_reduce_motion()));
    let travel = use_travel_group();
    let travel_transition = spring_of(should_reduce_motion());
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let field_id = input_id.clone();
    let left_field = input_id.clone();
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&listens_outside,), move |(listens_outside,)| {
        stop_listening(script);
        if !listens_outside {
            return;
        }
        let running = follow_outside_press(field_id.clone(), on_close);
        script.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_listening(script));
    let opened_list = list_id.clone();
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::ArrowDown {
            event.prevent_default();
            on_move.call(1);
            return;
        }
        if key == Key::ArrowUp {
            event.prevent_default();
            on_move.call(-1);
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            on_escape.call(());
            return;
        }
        let is_enter = key == Key::Enter;
        let opens = is_enter && is_listed;
        if opens {
            event.prevent_default();
            open_active(&opened_list, active_index);
        }
    };
    // The focus may move to the link to every result, which keeps the suggestions open.
    let close_when_leaving = move |_: FocusEvent| {
        spawn(close_when_left(left_field.clone(), on_close));
    };
    let rows = suggestions
        .iter()
        .copied()
        .zip(0..)
        .collect::<Vec<(&Article, i32)>>();
    let all_results_line = all_results_line_of(match_count, &query);
    let all_results_class = cn(&[ALL_RESULTS, FOCUS_RING]);
    let up_class = key_class_of(pressed == Some("key-up"));
    let down_class = key_class_of(pressed == Some("key-down"));
    let escape_class = key_class_of(pressed == Some("key-escape"));
    rsx! {
        div {
            onfocusout: close_when_leaving,
            class: "relative w-full max-w-xl text-start",
            label { r#for: input_id.clone(), class: "sr-only", "Search the help center" }
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-4 top-1/2 size-[18px] -translate-y-1/2" }
            Input {
                id: input_id.clone(),
                r#type: "search",
                role: "combobox",
                autocomplete: "off",
                "spellcheck": "false",
                aria_autocomplete: "list",
                aria_expanded: "{is_listed}",
                aria_controls: list_id.clone(),
                aria_activedescendant: active_id,
                placeholder: "Search payroll, people, taxes",
                value: query.clone(),
                on_value_change: move |value: String| on_type.call(value),
                onfocus: move |_| on_focus.call(()),
                onkeydown: handle_keys,
                class: "h-12 rounded-xl ps-11 pe-4 md:text-sm",
            }
            if presence.is_mounted() {
                div {
                    class: LIST,
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    if has_suggestions {
                        ul {
                            id: list_id.clone(),
                            role: "listbox",
                            aria_label: "Suggested articles",
                            class: "flex flex-col",
                            for (article, index) in rows {
                                SuggestionRow {
                                    key: "{article.id}",
                                    article,
                                    index,
                                    active_index,
                                    words: words.clone(),
                                    list_id: list_id.clone(),
                                    travel,
                                    travel_transition,
                                }
                            }
                        }
                    }
                    if !has_suggestions {
                        p { class: "text-muted-foreground px-3 py-3 text-[13px] text-pretty",
                            "{NO_MATCH}"
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 px-3 pt-2 pb-1.5",
                        if has_suggestions {
                            a {
                                href: SITE.search_href,
                                class: all_results_class,
                                "{all_results_line}"
                                ArrowRightIcon { class: "size-3.5" }
                            }
                        }
                        p {
                            aria_hidden: "true",
                            class: "text-muted-foreground ms-auto flex items-center gap-1 text-xs",
                            Kbd { class: up_class, "↑" }
                            Kbd { class: down_class, "↓" }
                            Kbd { class: escape_class, "Esc" }
                        }
                    }
                }
            }
        }
    }
}
