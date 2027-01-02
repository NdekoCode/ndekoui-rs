pub mod data;
pub mod integration_card;

use std::collections::HashMap;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{BlocksIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

fn count_badge_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(11.0))
}

fn clear_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1p5()
        .top_1_2()
        .flex()
        .size_6()
        .translate_y(relative(-0.5))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

type ConnectStates = HashMap<&'static str, ConnectState>;

type Attempts = HashMap<&'static str, u32>;

#[derive(Clone, PartialEq)]
struct EmptyLook {
    view: &'static str,
    query: String,
}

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

fn put_state(states: Signal<ConnectStates>, id: &'static str, state: ConnectState) {
    states.write().insert(id, state);
}

fn finish_connecting(
    states: Signal<ConnectStates>,
    attempts: Signal<Attempts>,
    integration: &'static Integration,
) {
    let id = integration.id;
    let attempt_count = attempts_of(&attempts.peek(), id);
    let outcome = outcome_of(integration, attempt_count);
    put_state(states, id, outcome);
    attempts.write().insert(id, attempt_count + 1);
}

struct EmptyView {
    key: Key,
    look: EmptyLook,
    on_clear_search: EventHandler<()>,
    on_browse_all: EventHandler<()>,
}

component!(EmptyView);

impl EmptyView {
    #[track_caller]
    pub fn new(look: EmptyLook) -> Self {
        Self {
            key: Key::here(),
            look,
            on_clear_search: Callback::new(|_| {}),
            on_browse_all: Callback::new(|_| {}),
        }
    }

    pub fn on_clear_search(mut self, on_clear_search: impl Fn(()) + 'static) -> Self {
        self.on_clear_search = Callback::new(on_clear_search);
        self
    }

    pub fn on_browse_all(mut self, on_browse_all: impl Fn(()) + 'static) -> Self {
        self.on_browse_all = Callback::new(on_browse_all);
        self
    }
}

impl RenderOnce for EmptyView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            look,
            on_clear_search,
            on_browse_all,
            ..
        } = self;

        let trimmed = look.query.trim();
        let has_query = !trimmed.is_empty();
        let is_connected_view = look.view == "connected";
        let is_nothing_connected = !has_query && is_connected_view;
        if is_nothing_connected {
            return div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .items_center()
                        .px_6()
                        .py_12()
                        .text_center(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .keycap_3d()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .size_9()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_lg),
                        )
                        .child(BlocksIcon::new()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mt_4()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("Nothing connected yet"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .mt_1()
                                .max_w_96()
                                .text_size(px(13.0))
                                .balance(),
                        )
                        .child("Connect a tool from the full list and it shows up here"),
                )
                .child(
                    Button::new()
                        .look(Look::new().mt_4())
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| on_browse_all.call(()))
                        .child("Browse all"),
                )
                .into_any_element();
        }
        let title = format!("No integration matches “{trimmed}”");
        let hint = search_hint_of(look.view);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .py_12()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(SearchIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .max_w_96()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(hint),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_4())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_clear_search.call(()))
                    .child(XIcon::new())
                    .child("Clear search"),
            )
            .into_any_element()
    }
}

struct CardRow {
    key: Key,
    item: CardItem,
    presence: PresenceRow,
    on_connect: EventHandler<&'static Integration>,
    on_disconnect: EventHandler<&'static Integration>,
}

component!(CardRow);

impl CardRow {
    #[track_caller]
    pub fn new(item: CardItem, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
        }
    }

    pub fn on_connect(mut self, on_connect: impl Fn(&'static Integration) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(&'static Integration) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }
}

impl RenderOnce for CardRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            on_connect,
            on_disconnect,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, CARD_MOTION);
        let integration = item.integration;
        div()
            .look(presence.look())
            .child(
                IntegrationCard::new(integration, item.state)
                    .on_connect(move |_| on_connect.call(integration))
                    .on_disconnect(move |_| on_disconnect.call(integration)),
            )
            .carried(presence)
    }
}

pub struct Integrations01 {
    key: Key,
}

component!(Integrations01);
ndekoui_gpui::default_new!(Integrations01);

#[allow(dead_code)]
impl Integrations01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Integrations01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let states = use_signal(window, cx, initial_states_of);
        let attempts: Signal<Attempts> = use_signal(window, cx, HashMap::new);
        let shown_view: Signal<&'static str> = use_signal(window, cx, || "all");
        let query = use_signal(window, cx, String::new);
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &CARD_LAYOUT, reduce);
        let list = use_presence_list(
            window,
            cx,
            &visible,
            |item: &CardItem| item.integration.id,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let empty = use_presence(window, cx, is_empty, EMPTY_MOTION);
        let kept_look = use_hook(window, cx, || {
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

        let connect = {
            let states = states.clone();
            move |integration: &'static Integration| {
                put_state(states, integration.id, ConnectState::Connecting);
                let finish = {
                    let attempts = attempts.clone();
                    let states = states.clone();
                    move || finish_connecting(states, attempts, integration)
                };
                timeouts.schedule(finish, CONNECTING_MS);
            }
        };
        let disconnect = move |integration: &'static Integration| {
            put_state(states, integration.id, ConnectState::Idle);
        };
        let pick_view = {
            let shown_view = shown_view.clone();
            move |value: String| {
                let Some(id) = view_id_of(&value) else {
                    return;
                };
                shown_view.set(id);
            }
        };
        let handle_search_key_down = {
            let query = query.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if !is_escape {
                    return;
                }
                prevent_default();
                query.set(String::new());
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_x_6()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(36.0)).flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(PAGE.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(PAGE.description),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(count_value),
                                    )
                                    .child(format!(" {noun}")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .lg(|look| look.flex_row().items_center()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_neg_4()
                                            .overflow_x_scroll()
                                            .px_4()
                                            .lg(|look| look.mx_0().px_0()),
                                    )
                                    .child(
                                        Tabs::new()
                                            .value(current_view)
                                            .on_value_change(pick_view)
                                            .child(
                                                TabsList::new()
                                                    .variant(TabsListVariant::Segmented)
                                                    .aria_label("Show integrations")
                                                    .children(VIEWS.iter().map(|option| {
                                                        TabsTab::new()
                                                            .key(option.id)
                                                            .value(option.id)
                                                            .child(option.label)
                                                            .when(
                                                                option.id == "connected",
                                                                |parent| {
                                                                    parent.child(
                                                                div()
                                                                    .look(count_badge_look())
                                                                    .child(
                                                                        MotionNumber::new()
                                                                            .value(count_value),
                                                                    ),
                                                            )
                                                                },
                                                            )
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .min_w_0()
                                            .lg(|look| look.ml_auto().w_64()),
                                    )
                                    .child(
                                        SearchIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .pointer_events_none()
                                                .absolute()
                                                .left_2p5()
                                                .top_1_2()
                                                .size_4()
                                                .translate_y(relative(-0.5)),
                                        ),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().pl_8().pr_9())
                                            .r#type("search")
                                            .value(current_query)
                                            .on_value_change({
                                                let query = query.clone();
                                                move |value: String| query.set(value)
                                            })
                                            .on_key_down(handle_search_key_down)
                                            .placeholder("Search integrations")
                                            .aria_label("Search integrations"),
                                    )
                                    .when(has_query, |parent| {
                                        parent.child(
                                            html::button()
                                                .look(clear_button_look())
                                                .on_click({
                                                    let query = query.clone();
                                                    move |_| query.set(String::new())
                                                })
                                                .aria_label("Clear search")
                                                .child(XIcon::new().look(Look::new().size_3p5())),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_3()
                                            .sm(|look| look.grid_cols(2))
                                            .lg(|look| look.grid_cols(3)),
                                    )
                                    .role(Role::List)
                                    .children(rows.into_iter().map(|row| {
                                        CardRow::new(row.item, row.presence)
                                            .key(row.key)
                                            .on_connect(connect)
                                            .on_disconnect(disconnect)
                                    })),
                            )
                            .when(empty.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(empty.look())
                                        .child(
                                            EmptyView::new(look)
                                                .on_clear_search(move |_| query.set(String::new()))
                                                .on_browse_all(move |_| shown_view.set("all")),
                                        )
                                        .carried(empty),
                                )
                            }),
                    ),
            )
    }
}
