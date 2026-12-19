pub mod data;
pub mod integration_card;

use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BlocksIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{
    INITIALLY_CONNECTED, INTEGRATIONS, Integration, PAGE, VIEWS, category_label_of, name_of,
};
use self::integration_card::{ConnectState, IntegrationCard};

const CONNECTING_MS: u64 = 900;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const CARD_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const CARD_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const CARD_LAYOUT: Transition = Transition::spring(0.3, 0.0);

const CARD_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    transition: CARD_TRANSITION,
    delay: 0.0,
    exit_transition: CARD_EXIT,
    exit_delay: 0.0,
};

const EMPTY_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: CARD_TRANSITION,
    delay: 0.0,
    exit_transition: CARD_EXIT,
    exit_delay: 0.0,
};

const COUNT_BADGE: &str = "bg-foreground/[0.06] text-muted-foreground inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[11px]";

const CLEAR_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute end-1.5 top-1/2 inline-flex size-6 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

type ConnectStates = HashMap<&'static str, ConnectState>;

type Attempts = HashMap<&'static str, u32>;

/// What the empty state shows, kept as it was while it leaves.
#[derive(Clone, PartialEq)]
struct EmptyLook {
    view: &'static str,
    query: String,
}

/// A card of the list with its state, so a leaving card keeps the state
/// it was drawn with, as React's leaving child keeps its props.
#[derive(Clone, PartialEq)]
struct CardItem {
    integration: &'static Integration,
    state: ConnectState,
}

fn initial_states_of() -> ConnectStates {
    let mut states = ConnectStates::new();
    for integration in INTEGRATIONS {
        let is_connected = INITIALLY_CONNECTED.contains(&integration.id);
        if is_connected {
            states.insert(integration.id, ConnectState::Connected);
        } else {
            states.insert(integration.id, ConnectState::Idle);
        }
    }
    states
}

fn state_of(states: &ConnectStates, id: &str) -> ConnectState {
    let found = states.get(id);
    let Some(state) = found else {
        return ConnectState::Idle;
    };
    *state
}

fn attempts_of(attempts: &Attempts, id: &str) -> u32 {
    let found = attempts.get(id);
    let Some(count) = found else {
        return 0;
    };
    *count
}

/// The view whose id is `value`, as React's `isViewId` guard.
fn view_id_of(value: &str) -> Option<&'static str> {
    let found = VIEWS.iter().find(|view| view.id == value);
    let view = found?;
    Some(view.id)
}

fn matches_query(integration: &Integration, query: &str) -> bool {
    let trimmed = query.trim();
    let needle = trimmed.to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let category = category_label_of(integration.category);
    let name = name_of(integration);
    let haystack = format!("{name} {} {category}", integration.description);
    let lowered = haystack.to_lowercase();
    lowered.contains(&needle)
}

fn matches_view(integration: &Integration, view: &str, states: &ConnectStates) -> bool {
    if view == "all" {
        return true;
    }
    if view == "connected" {
        let state = state_of(states, integration.id);
        return state == ConnectState::Connected;
    }
    integration.category == view
}

fn visible_of(view: &str, query: &str, states: &ConnectStates) -> Vec<CardItem> {
    let mut visible = Vec::new();
    for integration in INTEGRATIONS {
        let is_in_view = matches_view(integration, view, states);
        let is_found = matches_query(integration, query);
        let is_shown = is_in_view && is_found;
        if !is_shown {
            continue;
        }
        let state = state_of(states, integration.id);
        visible.push(CardItem { integration, state });
    }
    visible
}

/// The ids of the listed cards, which the slide follows.
fn layout_of(visible: &[CardItem]) -> String {
    let ids: Vec<&str> = visible.iter().map(|item| item.integration.id).collect();
    ids.join("\n")
}

fn connected_count_of(states: &ConnectStates) -> usize {
    let connected = states
        .values()
        .filter(|state| **state == ConnectState::Connected);
    connected.count()
}

fn connected_noun_of(count: usize) -> &'static str {
    if count == 1 {
        return "tool connected";
    }
    "tools connected"
}

fn outcome_of(integration: &Integration, attempts: u32) -> ConnectState {
    let is_first_attempt = attempts == 0;
    let is_blocked = integration.needs_approval && is_first_attempt;
    if is_blocked {
        return ConnectState::Failed;
    }
    ConnectState::Connected
}

fn search_hint_of(view: &str) -> String {
    if view == "all" {
        return "Try the name of a tool or a word from what it does".to_string();
    }
    if view == "connected" {
        return "Only connected tools are searched here, clear the search or open All".to_string();
    }
    let label = category_label_of(view);
    format!("Only {label} tools are searched here, clear the search or open All")
}

fn put_state(mut states: Signal<ConnectStates>, id: &'static str, state: ConnectState) {
    states.write().insert(id, state);
}

fn finish_connecting(
    states: Signal<ConnectStates>,
    mut attempts: Signal<Attempts>,
    integration: &'static Integration,
) {
    let id = integration.id;
    let attempt_count = attempts_of(&attempts.peek(), id);
    let outcome = outcome_of(integration, attempt_count);
    put_state(states, id, outcome);
    attempts.write().insert(id, attempt_count + 1);
}

/// What the list shows when no tool is left: a way back to every tool, or
/// a way out of the search.
#[component]
fn EmptyView(
    look: EmptyLook,
    on_clear_search: EventHandler<()>,
    on_browse_all: EventHandler<()>,
) -> Element {
    let trimmed = look.query.trim();
    let has_query = !trimmed.is_empty();
    let is_connected_view = look.view == "connected";
    let is_nothing_connected = !has_query && is_connected_view;
    if is_nothing_connected {
        return rsx! {
            div { class: "flex flex-col items-center px-6 py-12 text-center",
                span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                    BlocksIcon {}
                }
                p { class: "mt-4 text-sm font-medium", "Nothing connected yet" }
                p { class: "text-muted-foreground mt-1 max-w-sm text-[13px] text-balance",
                    "Connect a tool from the full list and it shows up here"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_browse_all.call(()),
                    class: "mt-4",
                    "Browse all"
                }
            }
        };
    }
    let title = format!("No integration matches \u{201c}{trimmed}\u{201d}");
    let hint = search_hint_of(look.view);
    rsx! {
        div { class: "flex flex-col items-center px-6 py-12 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                SearchIcon {}
            }
            p { class: "mt-4 text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground mt-1 max-w-sm text-[13px] text-balance",
                "{hint}"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| on_clear_search.call(()),
                class: "mt-4",
                XIcon {}
                "Clear search"
            }
        }
    }
}

/// One card of the list, scaling in and out as the view and the search
/// change it.
#[component]
fn CardRow(
    item: CardItem,
    presence: PresenceRow,
    on_connect: EventHandler<&'static Integration>,
    on_disconnect: EventHandler<&'static Integration>,
) -> Element {
    let presence = use_row_presence(presence, CARD_MOTION);
    let integration = item.integration;
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            IntegrationCard {
                integration,
                state: item.state,
                on_connect: move |_| on_connect.call(integration),
                on_disconnect: move |_| on_disconnect.call(integration),
            }
        }
    }
}

/// An integrations page: views by category with a live count of the
/// connected tools, a search, and a card per tool that connects, fails
/// once for a tool that needs an owner's approval, and disconnects.
#[component]
pub fn Integrations01() -> Element {
    let states = use_signal(initial_states_of);
    let attempts: Signal<Attempts> = use_signal(HashMap::new);
    let mut shown_view: Signal<&'static str> = use_signal(|| "all");
    let mut query = use_signal(String::new);
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let current_view = shown_view();
    let current_query = query();
    let current_states = states();
    let connected_count = connected_count_of(&current_states);
    let count_value = connected_count as f64;
    let noun = connected_noun_of(connected_count);
    let visible = visible_of(current_view, &current_query, &current_states);
    let is_empty = visible.is_empty();
    let has_query = !current_query.is_empty();
    let layout = layout_of(&visible);
    let slide = use_layout_slide();
    // Measures the cards before the list below changes the page.
    slide.follow(&layout, &CARD_LAYOUT, reduce);
    let list = use_presence_list(
        &visible,
        |item: &CardItem| item.integration.id,
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let empty = use_presence(is_empty, EMPTY_MOTION);
    let mut kept_look = use_hook(|| {
        CopyValue::new(EmptyLook {
            view: current_view,
            query: current_query.clone(),
        })
    });
    if is_empty {
        kept_look.set(EmptyLook {
            view: current_view,
            query: current_query.clone(),
        });
    }
    let look = kept_look.cloned();

    let connect = move |integration: &'static Integration| {
        put_state(states, integration.id, ConnectState::Connecting);
        let finish = move || finish_connecting(states, attempts, integration);
        timeouts.schedule(finish, CONNECTING_MS);
    };
    let disconnect = move |integration: &'static Integration| {
        put_state(states, integration.id, ConnectState::Idle);
    };
    let pick_view = move |value: String| {
        let Some(id) = view_id_of(&value) else {
            return;
        };
        shown_view.set(id);
    };
    let handle_search_key_down = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if !is_escape {
            return;
        }
        event.prevent_default();
        query.set(String::new());
    };

    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            div { class: "mx-auto flex w-full max-w-5xl flex-col gap-5 px-4 py-6 md:px-6 md:py-10",
                header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-2",
                    div { class: "flex max-w-xl flex-col gap-1",
                        h1 { class: "text-lg font-semibold text-balance", "{PAGE.title}" }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "{PAGE.description}"
                        }
                    }
                    p { class: "text-muted-foreground text-[13px]",
                        MotionNumber {
                            value: count_value,
                            class: "text-foreground font-medium",
                        }
                        " {noun}"
                    }
                }
                div { class: "flex flex-col gap-3 lg:flex-row lg:items-center",
                    div { class: "-mx-4 overflow-x-auto px-4 lg:mx-0 lg:px-0",
                        Tabs {
                            value: "{current_view}",
                            on_value_change: pick_view,
                            TabsList {
                                variant: TabsListVariant::Segmented,
                                aria_label: "Show integrations",
                                for option in VIEWS.iter() {
                                    TabsTab { key: "{option.id}", value: option.id,
                                        "{option.label}"
                                        if option.id == "connected" {
                                            span { class: COUNT_BADGE,
                                                MotionNumber { value: count_value }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "relative min-w-0 lg:ms-auto lg:w-64",
                        SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                        Input {
                            r#type: "search",
                            value: "{current_query}",
                            on_value_change: move |value: String| query.set(value),
                            onkeydown: handle_search_key_down,
                            placeholder: "Search integrations",
                            aria_label: "Search integrations",
                            class: "ps-8 pe-9",
                        }
                        if has_query {
                            button {
                                r#type: "button",
                                onclick: move |_| query.set(String::new()),
                                aria_label: "Clear search",
                                class: CLEAR_BUTTON,
                                XIcon { class: "size-3.5" }
                            }
                        }
                    }
                }
                AnimatedSize {
                    ul {
                        class: "grid gap-3 sm:grid-cols-2 lg:grid-cols-3",
                        "data-ndekoui-slide": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        for row in rows {
                            CardRow {
                                key: "{row.key}",
                                item: row.item,
                                presence: row.presence,
                                on_connect: connect,
                                on_disconnect: disconnect,
                            }
                        }
                    }
                    if empty.is_mounted() {
                        div {
                            style: empty.style(),
                            "data-ndekoui-presence": empty.mark(),
                            onmounted: move |event| empty.on_mounted(event),
                            EmptyView {
                                look,
                                on_clear_search: move |_| query.set(String::new()),
                                on_browse_all: move |_| shown_view.set("all"),
                            }
                        }
                    }
                }
            }
        }
    }
}
