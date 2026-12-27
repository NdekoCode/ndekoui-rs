use dioxus::prelude::*;

use crate::components::crypto_09::parts::activity::{
    ACTIVITY, Activity, MoveKind, MoveSummary, days_of,
};
use crate::components::crypto_09::parts::panel::{DetailRow, Illustrative, LINK_ROW, Panel};
use crate::components::crypto_09::parts::wallet::{network_of, token_of, usd_of};
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::segments::{Segment, Segments};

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

#[component]
fn ActivityRow(
    activity: &'static Activity,
    is_open: bool,
    on_toggle: EventHandler<u32>,
) -> Element {
    let token = token_of(activity.symbol);
    let network = network_of(token.network);
    let worth = usd_of(activity.amount * token.price);
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                class: LINK_ROW,
                onclick: move |_| on_toggle.call(activity.id),
                MoveSummary { activity }
            }
            Fold { open: is_open,
                div { class: "bg-foreground/[0.03] mx-2.5 mb-2 flex flex-col gap-2 rounded-lg p-3",
                    DetailRow { label: "Network", "{network.name}" }
                    DetailRow { label: "Worth", "{worth}" }
                    DetailRow { label: "State", {note_of(activity.kind)} }
                }
            }
        }
    }
}

#[component]
pub fn Crypto09() -> Element {
    let mut filter = use_signal(|| "all".to_string());
    let mut shows_all = use_signal(|| false);
    let mut opened = use_signal(|| None::<u32>);
    let days = days_of(shown_moves(&filter(), shows_all()));
    let hidden = hidden_count(&filter(), shows_all());

    rsx! {
        Panel { title: "Activity",
            Segments {
                value: filter(),
                segments: segments(),
                label: "Kind of transaction",
                on_value_change: move |next: String| {
                    opened.set(None);
                    filter.set(next);
                },
            }
            for day in days {
                section { key: "{day.name}", class: "flex flex-col gap-1",
                    h4 { class: "text-muted-foreground text-xs", "{day.name}" }
                    ul { class: "-mx-2.5 flex flex-col",
                        for activity in day.moves {
                            ActivityRow {
                                key: "{activity.id}",
                                activity,
                                is_open: opened() == Some(activity.id),
                                on_toggle: move |id: u32| {
                                    let next = toggled(opened(), id);
                                    opened.set(next);
                                },
                            }
                        }
                    }
                }
            }
            if hidden > 0 {
                Button {
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    onclick: move |_| shows_all.set(true),
                    {older_label_of(hidden)}
                }
            }
            Illustrative { text: "Illustrative transactions and prices" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
