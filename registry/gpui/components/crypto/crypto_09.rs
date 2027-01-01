use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::activity::{
    ACTIVITY, Activity, MoveKind, MoveSummary, days_of,
};
use crate::components::crypto::parts::panel::{DetailRow, Illustrative, Panel, link_row_look};
use crate::components::crypto::parts::wallet::{network_of, token_of, usd_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::segments::{Segment, Segments};

const FIRST_PAGE: usize = 6;

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("sent", "Sent"),
        Segment::new("received", "Received"),
        Segment::new("failed", "Failed"),
    ]
}

fn is_in_filter(kind: MoveKind, filter: &str) -> bool {
    match filter {
        "sent" => kind == MoveKind::Sent,
        "received" => kind == MoveKind::Received,
        "failed" => kind == MoveKind::Failed,
        _ => true,
    }
}

fn found_moves(filter: &str) -> Vec<&'static Activity> {
    ACTIVITY
        .iter()
        .filter(|activity| is_in_filter(activity.kind, filter))
        .collect()
}

fn shown_moves(filter: &str, shows_all: bool) -> Vec<&'static Activity> {
    let mut moves = found_moves(filter);
    if !shows_all {
        moves.truncate(FIRST_PAGE);
    }
    moves
}

fn hidden_count(filter: &str, shows_all: bool) -> usize {
    if shows_all {
        return 0;
    }
    found_moves(filter).len().saturating_sub(FIRST_PAGE)
}

fn older_label_of(count: usize) -> String {
    let moves = count_of(count, "older transaction", None);
    format!("Show {moves}")
}

fn toggled(open: Option<u32>, id: u32) -> Option<u32> {
    let is_open = open == Some(id);
    if is_open {
        return None;
    }
    Some(id)
}

fn note_of(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Failed => "Out of fee. Nothing left the wallet.",
        _ => "Final, 12 confirmations.",
    }
}

struct ActivityRow {
    key: Key,
    activity: &'static Activity,
    is_open: bool,
    on_toggle: EventHandler<u32>,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(activity: &'static Activity) -> Self {
        Self {
            key: Key::here(),
            activity,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            activity,
            is_open,
            on_toggle,
            ..
        } = self;

        let token = token_of(activity.symbol);
        let network = network_of(token.network);
        let worth = usd_of(activity.amount * token.price);
        div()
            .child(
                html::button()
                    .look(link_row_look())
                    .aria_expanded(is_open)
                    .on_click({
                        let activity = activity.clone();
                        move |_| on_toggle.call(activity.id)
                    })
                    .child(MoveSummary::new(activity)),
            )
            .child(
                Fold::new().open(is_open).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .mx_2p5()
                                .mb_2()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .p_3(),
                        )
                        .child(DetailRow::new().label("Network").child(network.name))
                        .child(DetailRow::new().label("Worth").child(worth))
                        .child(
                            DetailRow::new()
                                .label("State")
                                .child(note_of(activity.kind)),
                        ),
                ),
            )
    }
}

pub struct Crypto09 {
    key: Key,
}

component!(Crypto09);
ndekoui_gpui::default_new!(Crypto09);

#[allow(dead_code)]
impl Crypto09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let filter = use_signal(window, cx, || "all".to_string());
        let shows_all = use_signal(window, cx, || false);
        let opened = use_signal(window, cx, || None::<u32>);
        let days = days_of(shown_moves(&filter(), shows_all()));
        let hidden = hidden_count(&filter(), shows_all());

        Panel::new()
            .title("Activity")
            .child(
                Segments::new()
                    .value(filter())
                    .segments(segments())
                    .label("Kind of transaction")
                    .on_value_change({
                        let opened = opened.clone();
                        move |next: String| {
                            opened.set(None);
                            filter.set(next);
                        }
                    }),
            )
            .children(days.into_iter().map(|day| {
                div()
                    .id(day.name)
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(day.name),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_neg_2p5().flex().flex_col())
                            .role(Role::List)
                            .children(day.moves.into_iter().map(|activity| {
                                ActivityRow::new(activity)
                                    .key(activity.id.to_string())
                                    .is_open(opened() == Some(activity.id))
                                    .on_toggle({
                                        let opened = opened.clone();
                                        move |id: u32| {
                                            let next = toggled(opened(), id);
                                            opened.set(next);
                                        }
                                    })
                            })),
                    )
            }))
            .when(hidden > 0, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().w_full())
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| shows_all.set(true))
                        .child(older_label_of(hidden)),
                )
            })
            .child(Illustrative::new().text("Illustrative transactions and prices"))
    }
}
