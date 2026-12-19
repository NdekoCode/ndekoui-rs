pub mod data;
pub mod integration_card;

use std::collections::HashMap;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BlocksIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{
    INITIALLY_CONNECTED, INTEGRATIONS, Integration, PAGE, VIEWS, View, category_label_of, name_of,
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

fn visible_of(view: &str, query: &str, states: &ConnectStates) -> Vec<&'static Integration> {
    let mut visible = Vec::new();
    for integration in INTEGRATIONS {
        let is_in_view = matches_view(integration, view, states);
        let is_found = matches_query(integration, query);
        let is_shown = is_in_view && is_found;
        if is_shown {
            visible.push(integration);
        }
    }
    visible
}

fn is_listed_in(visible: &[&'static Integration], id: &str) -> bool {
    visible.iter().any(|integration| integration.id == id)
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

/// The state a card shows: the current one while the card is listed, the
/// last one while it leaves, as React's leaving child keeps its props.
fn kept_state_of(
    current: ConnectState,
    is_listed: bool,
    last: Option<ConnectState>,
) -> ConnectState {
    if is_listed {
        return current;
    }
    let Some(kept) = last else {
        return current;
    };
    kept
}

fn kept_look_of(current: EmptyLook, is_shown: bool, last: Option<&EmptyLook>) -> EmptyLook {
    if is_shown {
        return current;
    }
    let Some(kept) = last else {
        return current;
    };
    kept.clone()
}

fn put_state(states: RwSignal<ConnectStates>, id: &'static str, state: ConnectState) {
    states.update(|current| {
        current.insert(id, state);
    });
}

fn finish_connecting(
    states: RwSignal<ConnectStates>,
    attempts: RwSignal<Attempts>,
    integration: &'static Integration,
) {
    let id = integration.id;
    let attempt_count = attempts.with_untracked(|current| attempts_of(current, id));
    let outcome = outcome_of(integration, attempt_count);
    put_state(states, id, outcome);
    attempts.update(|current| {
        current.insert(id, attempt_count + 1);
    });
}

fn nothing_connected_of(on_browse_all: Callback<()>) -> impl IntoView + use<> {
    let browse = move |_: ev::MouseEvent| on_browse_all.run(());
    view! {
        <div class="flex flex-col items-center px-6 py-12 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <BlocksIcon />
            </span>
            <p class="mt-4 text-sm font-medium">"Nothing connected yet"</p>
            <p class="text-muted-foreground mt-1 max-w-sm text-[13px] text-balance">
                "Connect a tool from the full list and it shows up here"
            </p>
            <Button variant=ButtonVariant::Outline on_click=browse class="mt-4">
                "Browse all"
            </Button>
        </div>
    }
}

fn no_match_of(trimmed: &str, view: &str, on_clear_search: Callback<()>) -> impl IntoView + use<> {
    let clear = move |_: ev::MouseEvent| on_clear_search.run(());
    let title = format!("No integration matches \u{201c}{trimmed}\u{201d}");
    let hint = search_hint_of(view);
    view! {
        <div class="flex flex-col items-center px-6 py-12 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <SearchIcon />
            </span>
            <p class="mt-4 text-sm font-medium">{title}</p>
            <p class="text-muted-foreground mt-1 max-w-sm text-[13px] text-balance">{hint}</p>
            <Button variant=ButtonVariant::Outline on_click=clear class="mt-4">
                <XIcon />
                "Clear search"
            </Button>
        </div>
    }
}

/// What the list shows when no tool is left: a way back to every tool, or
/// a way out of the search.
#[component]
fn EmptyView(
    look: Memo<EmptyLook>,
    on_clear_search: Callback<()>,
    on_browse_all: Callback<()>,
) -> impl IntoView {
    move || {
        let current = look.get();
        let trimmed = current.query.trim();
        let has_query = !trimmed.is_empty();
        let is_connected_view = current.view == "connected";
        let is_nothing_connected = !has_query && is_connected_view;
        if is_nothing_connected {
            return nothing_connected_of(on_browse_all).into_any();
        }
        no_match_of(trimmed, current.view, on_clear_search).into_any()
    }
}

/// One tab of the views, the Connected one with its count.
fn view_tab_of(option: &'static View, connected_count: Memo<usize>) -> impl IntoView + use<> {
    let is_connected_tab = option.id == "connected";
    let count_value = Signal::derive(move || connected_count.get() as f64);
    let badge = is_connected_tab.then(|| {
        view! {
            <span class=COUNT_BADGE>
                <MotionNumber value=count_value />
            </span>
        }
    });
    view! {
        <TabsTab value=option.id>
            {option.label}
            {badge}
        </TabsTab>
    }
}

/// One card of the list, scaling in and out as the view and the search
/// change it.
#[component]
fn CardRow(
    integration: &'static Integration,
    presence: PresenceRow,
    states: RwSignal<ConnectStates>,
    visible: Memo<Vec<&'static Integration>>,
    on_connect: Callback<&'static Integration>,
    on_disconnect: Callback<&'static Integration>,
) -> impl IntoView {
    let presence = use_row_presence(presence, CARD_MOTION);
    let id = integration.id;
    let state = Memo::new(move |last: Option<&ConnectState>| {
        let current = states.with(|current| state_of(current, id));
        let is_listed = visible.with(|shown| is_listed_in(shown, id));
        let last = last.copied();
        kept_state_of(current, is_listed, last)
    });
    let connect = Callback::new(move |_: ()| on_connect.run(integration));
    let disconnect = Callback::new(move |_: ()| on_disconnect.run(integration));
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <IntegrationCard
                integration=integration
                state=state
                on_connect=connect
                on_disconnect=disconnect
            />
        </li>
    }
}

/// An integrations page: views by category with a live count of the
/// connected tools, a search, and a card per tool that connects, fails
/// once for a tool that needs an owner's approval, and disconnects.
#[component]
pub fn Integrations01() -> impl IntoView {
    let states = RwSignal::new(initial_states_of());
    let attempts: RwSignal<Attempts> = RwSignal::new(HashMap::new());
    let shown_view: RwSignal<&'static str> = RwSignal::new("all");
    let query = RwSignal::new(String::new());
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let connected_count = Memo::new(move |_| states.with(connected_count_of));
    let count_value = Signal::derive(move || connected_count.get() as f64);
    let noun = move || connected_noun_of(connected_count.get());
    let visible = Memo::new(move |_| {
        let current_view = shown_view.get();
        let current_query = query.get();
        states.with(|current| visible_of(current_view, &current_query, current))
    });
    let is_empty = Signal::derive(move || visible.with(Vec::is_empty));
    let has_query = move || query.with(|current| !current.is_empty());
    let empty_look = Memo::new(move |last: Option<&EmptyLook>| {
        let current = EmptyLook {
            view: shown_view.get(),
            query: query.get(),
        };
        let is_shown = is_empty.get();
        kept_look_of(current, is_shown, last)
    });

    let connect = Callback::new(move |integration: &'static Integration| {
        put_state(states, integration.id, ConnectState::Connecting);
        let finish = move || finish_connecting(states, attempts, integration);
        timeouts.schedule(finish, CONNECTING_MS);
    });
    let disconnect = Callback::new(move |integration: &'static Integration| {
        put_state(states, integration.id, ConnectState::Idle);
    });
    let clear_search = Callback::new(move |_: ()| query.set(String::new()));
    let browse_all = Callback::new(move |_: ()| shown_view.set("all"));
    let pick_view = move |value: String| {
        let Some(id) = view_id_of(&value) else {
            return;
        };
        shown_view.set(id);
    };
    let tab_value = Signal::derive(move || shown_view.get().to_string());
    let query_value = Signal::derive(move || query.get());
    let change_query = move |value: String| query.set(value);
    let handle_search_key_down = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if !is_escape {
            return;
        }
        event.prevent_default();
        query.set(String::new());
    };
    let clear_query = move |_: ev::MouseEvent| query.set(String::new());
    let tabs = move || {
        let tabs = VIEWS
            .iter()
            .map(|option| view_tab_of(option, connected_count));
        tabs.collect_view()
    };

    let slide = use_layout_slide();
    let drawn = RwSignal::new(visible.get_untracked());
    // Effects run after mount, and never on the server. The cards are
    // measured before the page shows the new list, then slide there.
    Effect::new(move |_| {
        let next = visible.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(CARD_LAYOUT, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |integration: &&'static Integration| integration.id,
        PresenceMode::PopLayout,
    );
    let empty = use_presence(is_empty, EMPTY_MOTION);

    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-5xl flex-col gap-5 px-4 py-6 md:px-6 md:py-10">
                <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-2">
                    <div class="flex max-w-xl flex-col gap-1">
                        <h1 class="text-lg font-semibold text-balance">{PAGE.title}</h1>
                        <p class="text-muted-foreground text-[13px] text-pretty">
                            {PAGE.description}
                        </p>
                    </div>
                    <p class="text-muted-foreground text-[13px]">
                        <MotionNumber value=count_value class="text-foreground font-medium" />
                        " "
                        {noun}
                    </p>
                </header>
                <div class="flex flex-col gap-3 lg:flex-row lg:items-center">
                    <div class="-mx-4 overflow-x-auto px-4 lg:mx-0 lg:px-0">
                        <Tabs value=tab_value on_value_change=pick_view>
                            <TabsList
                                variant=TabsListVariant::Segmented
                                attr:aria-label="Show integrations"
                            >
                                {tabs}
                            </TabsList>
                        </Tabs>
                    </div>
                    <div class="relative min-w-0 lg:ms-auto lg:w-64">
                        <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                        <Input
                            attr:r#type="search"
                            value=query_value
                            on_value_change=change_query
                            on:keydown=handle_search_key_down
                            attr:placeholder="Search integrations"
                            attr:aria-label="Search integrations"
                            class="ps-8 pe-9"
                        />
                        <Show when=has_query>
                            <button
                                type="button"
                                on:click=clear_query
                                aria-label="Clear search"
                                class=CLEAR_BUTTON
                            >
                                <XIcon class="size-3.5" />
                            </button>
                        </Show>
                    </div>
                </div>
                <AnimatedSize>
                    <ul class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3" node_ref=slide.node()>
                        <For each=move || rows.rows() key=|row| row.key let:row>
                            <CardRow
                                integration=row.item
                                presence=row.presence
                                states=states
                                visible=visible
                                on_connect=connect
                                on_disconnect=disconnect
                            />
                        </For>
                    </ul>
                    <Show when=move || empty.is_mounted()>
                        <div style=move || empty.style() node_ref=empty.node()>
                            <EmptyView
                                look=empty_look
                                on_clear_search=clear_search
                                on_browse_all=browse_all
                            />
                        </div>
                    </Show>
                </AnimatedSize>
            </div>
        </div>
    }
}
