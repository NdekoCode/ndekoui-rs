use ndekoui_gpui::icons::{ArrowDownLeftIcon, ArrowLeftRightIcon, ArrowUpRightIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::wallet::token_amount_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Sent,
    Received,
    Swapped,
    Failed,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Activity {
    pub id: u32,
    pub kind: MoveKind,
    pub day: &'static str,
    pub time: &'static str,
    pub party: &'static str,
    pub symbol: &'static str,
    pub amount: f64,
}

pub static ACTIVITY: [Activity; 9] = [
    Activity {
        id: 1,
        kind: MoveKind::Received,
        day: "Today",
        time: "14:02",
        party: "Ines Varga",
        symbol: "TRN",
        amount: 1.75,
    },
    Activity {
        id: 2,
        kind: MoveKind::Swapped,
        day: "Today",
        time: "09:41",
        party: "TRN for VELD",
        symbol: "VELD",
        amount: 38.1,
    },
    Activity {
        id: 3,
        kind: MoveKind::Sent,
        day: "Yesterday",
        time: "18:31",
        party: "Studio rent",
        symbol: "OXD",
        amount: 420.0,
    },
    Activity {
        id: 4,
        kind: MoveKind::Failed,
        day: "Yesterday",
        time: "18:26",
        party: "Studio rent",
        symbol: "OXD",
        amount: 420.0,
    },
    Activity {
        id: 5,
        kind: MoveKind::Sent,
        day: "Monday 14 December",
        time: "11:15",
        party: "Tomas Lindqvist",
        symbol: "FRNL",
        amount: 4.5,
    },
    Activity {
        id: 6,
        kind: MoveKind::Received,
        day: "Monday 14 December",
        time: "08:03",
        party: "Savings vault",
        symbol: "LMTH",
        amount: 11.4,
    },
    Activity {
        id: 7,
        kind: MoveKind::Swapped,
        day: "Friday 11 December",
        time: "20:48",
        party: "OXD for QORI",
        symbol: "QORI",
        amount: 390.0,
    },
    Activity {
        id: 8,
        kind: MoveKind::Received,
        day: "Friday 11 December",
        time: "16:20",
        party: "Mara Oduya",
        symbol: "TRN",
        amount: 6.2,
    },
    Activity {
        id: 9,
        kind: MoveKind::Sent,
        day: "Friday 11 December",
        time: "10:05",
        party: "Ines Varga",
        symbol: "VELD",
        amount: 25.0,
    },
];

pub struct Day {
    pub name: &'static str,
    pub moves: Vec<&'static Activity>,
}

pub fn verb_of(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Sent => "Sent",
        MoveKind::Received => "Received",
        MoveKind::Swapped => "Swapped",
        MoveKind::Failed => "Failed",
    }
}

pub fn signed_amount_of(activity: &Activity) -> String {
    let amount = token_amount_of(activity.amount, activity.symbol);
    match activity.kind {
        MoveKind::Sent => format!("-{amount}"),
        MoveKind::Received | MoveKind::Swapped => format!("+{amount}"),
        MoveKind::Failed => amount,
    }
}

fn shown_amount_of(activity: &Activity, is_hidden: bool) -> String {
    if is_hidden {
        return "••••".to_string();
    }
    signed_amount_of(activity)
}

pub fn move_ink_of(kind: MoveKind) -> Look {
    match kind {
        MoveKind::Received | MoveKind::Swapped => {
            Look::new().text_color(theme().success_foreground)
        }
        MoveKind::Failed => Look::new()
            .text_color(theme().muted_foreground)
            .line_through(),
        MoveKind::Sent => Look::new().text_color(theme().foreground),
    }
}

pub fn days_of(moves: Vec<&'static Activity>) -> Vec<Day> {
    let mut days: Vec<Day> = Vec::new();
    for activity in moves {
        let open_day = days.last_mut().filter(|day| day.name == activity.day);
        if let Some(day) = open_day {
            day.moves.push(activity);
            continue;
        }
        days.push(Day {
            name: activity.day,
            moves: vec![activity],
        });
    }
    days
}

fn glyph_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_look(|look| look.size_4())
}

fn move_icon(kind: MoveKind) -> AnyElement {
    match kind {
        MoveKind::Sent => ArrowUpRightIcon::new().into_any_element(),
        MoveKind::Received => ArrowDownLeftIcon::new().into_any_element(),
        MoveKind::Swapped => ArrowLeftRightIcon::new().into_any_element(),
        MoveKind::Failed => XIcon::new().into_any_element(),
    }
}

pub struct MoveSummary {
    key: Key,
    activity: &'static Activity,
    is_hidden: bool,
}

component!(MoveSummary);

#[allow(dead_code)]
impl MoveSummary {
    #[track_caller]
    pub fn new(activity: &'static Activity) -> Self {
        Self {
            key: Key::here(),
            activity,
            is_hidden: false,
        }
    }

    pub fn is_hidden(mut self, is_hidden: bool) -> Self {
        self.is_hidden = is_hidden;
        self
    }
}

impl RenderOnce for MoveSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            activity,
            is_hidden,
            ..
        } = self;

        let verb = verb_of(activity.kind);
        let ink = move_ink_of(activity.kind);
        let amount = shown_amount_of(activity, is_hidden);
        div()
            .look(Look::new().flex().min_w_0().flex_1().items_center().gap_3())
            .child(
                div()
                    .look(glyph_look())
                    .data("aria-hidden", true)
                    .child(move_icon(activity.kind)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(activity.party),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{verb}, {}", activity.time)),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().flex_shrink_0().text_size(px(13.0)).tabular(),
                        ink,
                    ]))
                    .child(amount),
            )
            .into_any_element()
    }
}
