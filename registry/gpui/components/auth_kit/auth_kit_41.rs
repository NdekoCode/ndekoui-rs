use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::AccountPanel;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const ALL: &str = "all";

const ACTORS: [&str; 3] = ["Ines Valcourt", "Oskar Lindqvist-Moreau", "Priya Sandhill"];

const DAYS: [&str; 2] = ["Today", "Yesterday"];

fn event_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .px_4()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .sm(|look| look.px_5())
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

#[derive(PartialEq, Clone)]
struct LogEvent {
    id: &'static str,
    day: &'static str,
    time: &'static str,
    kind: &'static str,
    actor: &'static str,
    text: &'static str,
    before: &'static str,
    after: &'static str,
    place: &'static str,
}

const EVENTS: [LogEvent; 7] = [
    LogEvent {
        id: "ev-7",
        day: "Today",
        time: "14:32",
        kind: "people",
        actor: "Ines Valcourt",
        text: "changed the role of Tomas Reyle",
        before: "Member",
        after: "Viewer",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-6",
        day: "Today",
        time: "11:08",
        kind: "security",
        actor: "Oskar Lindqvist-Moreau",
        text: "created the API key Website build",
        before: "No key",
        after: "Read access",
        place: "Ghent, 198.51.100.7",
    },
    LogEvent {
        id: "ev-5",
        day: "Today",
        time: "09:15",
        kind: "people",
        actor: "Priya Sandhill",
        text: "accepted the invitation",
        before: "Pending",
        after: "Member",
        place: "Lisbon, 192.0.2.61",
    },
    LogEvent {
        id: "ev-4",
        day: "Yesterday",
        time: "18:47",
        kind: "security",
        actor: "Ines Valcourt",
        text: "made two-factor required",
        before: "Optional",
        after: "Required in 14 days",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-3",
        day: "Yesterday",
        time: "16:20",
        kind: "billing",
        actor: "Ines Valcourt",
        text: "changed the billing email",
        before: "ines@fernhollow.example",
        after: "accounts@fernhollow.example",
        place: "Porto, 203.0.113.24",
    },
    LogEvent {
        id: "ev-2",
        day: "Yesterday",
        time: "10:02",
        kind: "people",
        actor: "Oskar Lindqvist-Moreau",
        text: "removed Lena Marsh",
        before: "Viewer",
        after: "No access",
        place: "Ghent, 198.51.100.7",
    },
    LogEvent {
        id: "ev-1",
        day: "Yesterday",
        time: "09:41",
        kind: "security",
        actor: "Priya Sandhill",
        text: "added a passkey",
        before: "Password only",
        after: "Password or passkey",
        place: "Lisbon, 192.0.2.61",
    },
];

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new(ALL, "All"),
        Segment::new("people", "People"),
        Segment::new("security", "Security"),
        Segment::new("billing", "Billing"),
    ]
}

fn actor_items() -> Vec<ItemLabel> {
    let mut items = vec![ItemLabel::new(ALL, "Everyone")];
    for actor in ACTORS {
        items.push(ItemLabel::new(actor, actor));
    }
    items
}

fn is_picked(filter: &str, value: &str) -> bool {
    let is_open = filter == ALL;
    let is_same = filter == value;
    is_open || is_same
}

fn is_found(event: &LogEvent, search: &str) -> bool {
    let query = search.trim().to_lowercase();
    let sentence = format!("{} {}", event.actor, event.text);
    sentence.to_lowercase().contains(&query)
}

fn is_shown(event: &LogEvent, search: &str, kind: &str, actor: &str) -> bool {
    let has_kind = is_picked(kind, event.kind);
    let has_actor = is_picked(actor, event.actor);
    let has_text = is_found(event, search);
    has_kind && has_actor && has_text
}

fn shown_of(search: &str, kind: &str, actor: &str) -> Vec<&'static LogEvent> {
    let mut shown: Vec<&'static LogEvent> = EVENTS.iter().collect();
    shown.retain(|event| is_shown(event, search, kind, actor));
    shown
}

fn events_on(shown: &[&'static LogEvent], day: &str) -> Vec<&'static LogEvent> {
    let mut events = shown.to_vec();
    events.retain(|event| event.day == day);
    events
}

fn chevron_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn toggled(open: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if open == Some(id) {
        return None;
    }
    Some(id)
}

fn details_id_of(event: &LogEvent) -> String {
    format!("auth-kit-41-{}", event.id)
}

struct EventRow {
    key: Key,
    event: &'static LogEvent,
    is_open: bool,
    on_toggle: EventHandler<()>,
}

component!(EventRow);

impl EventRow {
    #[track_caller]
    pub fn new(event: &'static LogEvent) -> Self {
        Self {
            key: Key::here(),
            event,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for EventRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            event,
            is_open,
            on_toggle,
            ..
        } = self;

        let details_id = details_id_of(event);
        div()
            .child(
                html::button()
                    .look(event_look())
                    .aria_expanded(is_open)
                    .on_click(move |_| on_toggle.call(()))
                    .child(
                        Avatar::new()
                            .look(Look::new().size_7().flex_shrink_0())
                            .seed(event.actor),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(event.actor),
                            )
                            .child(format!(" {}", event.text)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(event.time),
                    )
                    .child(ChevronDownIcon::new().look(cn([chevron_look(), chevron_of(is_open)]))),
            )
            .child(
                Fold::new().open(is_open).id(details_id.clone()).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .mx_4()
                                .mb_3()
                                .grid()
                                .grid_columns(&[Track::Rem(4.0), Track::Fr(1.0)])
                                .gap_x_3()
                                .gap_y_2()
                                .rounded(theme().radius_lg)
                                .p_3()
                                .text_xs()
                                .line_height(rems(1.0))
                                .sm(|look| look.mx_5()),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("Before"),
                        )
                        .child(div().look(Look::new()).child(event.before))
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("After"),
                        )
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(event.after),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("From"),
                        )
                        .child(div().look(Look::new().tabular()).child(event.place)),
                ),
            )
    }
}

pub struct AuthKit41 {
    key: Key,
}

component!(AuthKit41);
ndekoui_gpui::default_new!(AuthKit41);

#[allow(dead_code)]
impl AuthKit41 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit41 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let search = use_signal(window, cx, String::new);
        let kind = use_signal(window, cx, || ALL.to_string());
        let actor = use_signal(window, cx, || ALL.to_string());
        let open = use_signal(window, cx, || Some("ev-7"));
        let shown = shown_of(&search.read(), &kind.read(), &actor.read());
        let shown_count = shown.len();
        let change_actor = {
            move |value: Option<String>| {
                let next = value.unwrap_or_else(|| ALL.to_string());
                actor.set(next);
            }
        };
        let clear = {
            move |_: ClickEvent| {
                search.set(String::new());
                kind.set(ALL.to_string());
                actor.set(ALL.to_string());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Audit log")
            .line("Everything that changed in Fernhollow, kept for 90 days")
            .action(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(count_of(shown_count, "event", None))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .pb_2()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(11.0)),
                            )
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_2p5()
                                        .my_auto()
                                        .size_4(),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search events")
                                    .placeholder("Search events")
                                    .value(search())
                                    .on_value_change(move |value: String| search.set(value)),
                            ),
                    )
                    .child(
                        Select::new()
                            .items(actor_items())
                            .value(Some(actor()))
                            .on_value_change(change_actor)
                            .child(
                                SelectTrigger::new()
                                    .look(Look::new().w_40())
                                    .aria_label("Person")
                                    .child(SelectValue::new()),
                            )
                            .child(
                                SelectContent::new()
                                    .align(Align::End)
                                    .child(SelectItem::new().value(ALL).child("Everyone"))
                                    .children(ACTORS.into_iter().map(|name| {
                                        SelectItem::new().key(name).value(name).child(name)
                                    })),
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_full().sm(|look| look.w_auto()))
                            .value(kind())
                            .segments(kind_segments())
                            .label("Kind of event")
                            .on_value_change(move |value: String| kind.set(value)),
                    ),
            )
            .when(shown_count == 0, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .mx_4()
                                .mt_1()
                                .mb_4()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_3()
                                .rounded(theme().radius_lg)
                                .px_4()
                                .py_10()
                                .text_center()
                                .sm(|look| look.mx_5()),
                        )
                        .role(Role::Status)
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("No event matches these filters."),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(clear)
                                .child("Clear the filters"),
                        ),
                )
            })
            .child(
                div().look(Look::new().flex().flex_col().pb_2()).children(
                    DAYS.into_iter()
                        .filter(|&day| !events_on(&shown, day).is_empty())
                        .map(|day| {
                            div()
                                .id(day)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_4()
                                                .pt_3()
                                                .pb_1()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .sm(|look| look.px_5()),
                                        )
                                        .child(day),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .role(Role::List)
                                        .children(events_on(&shown, day).into_iter().map(
                                            |event| {
                                                EventRow::new(event)
                                                    .key(event.id)
                                                    .is_open(open() == Some(event.id))
                                                    .on_toggle({
                                                        move |_: ()| {
                                                            let next =
                                                                toggled(*open.peek(), event.id);
                                                            open.set(next);
                                                        }
                                                    })
                                            },
                                        )),
                                )
                        }),
                ),
            )
    }
}
