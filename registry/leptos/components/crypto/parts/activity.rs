#![allow(dead_code, reason = "each screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownLeftIcon, ArrowLeftRightIcon, ArrowUpRightIcon, XIcon};

use crate::components::crypto::parts::wallet::token_amount_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Sent,
    Received,
    Swapped,
    Failed,
}

#[derive(Debug, PartialEq)]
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

pub fn move_ink_of(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Received | MoveKind::Swapped => "text-success-foreground",
        MoveKind::Failed => "text-muted-foreground line-through",
        MoveKind::Sent => "text-foreground",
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

const GLYPH: &str = "bg-foreground/[0.05] text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&>svg]:size-4";

fn move_icon(kind: MoveKind) -> AnyView {
    match kind {
        MoveKind::Sent => view! { <ArrowUpRightIcon /> }.into_any(),
        MoveKind::Received => view! { <ArrowDownLeftIcon /> }.into_any(),
        MoveKind::Swapped => view! { <ArrowLeftRightIcon /> }.into_any(),
        MoveKind::Failed => view! { <XIcon /> }.into_any(),
    }
}

#[component]
pub fn MoveSummary(
    activity: &'static Activity,
    #[prop(into, optional)] is_hidden: Signal<bool>,
) -> impl IntoView {
    let verb = verb_of(activity.kind);
    let amount = move || shown_amount_of(activity, is_hidden.get());
    let amount_class = cn(&[
        "shrink-0 text-[13px] tabular-nums",
        move_ink_of(activity.kind),
    ]);
    view! {
        <span aria-hidden="true" class=GLYPH>
            {move_icon(activity.kind)}
        </span>
        <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-[13px] font-medium">{activity.party}</span>
            <span class="text-muted-foreground text-xs tabular-nums">
                {verb} ", " {activity.time}
            </span>
        </span>
        <span class=amount_class>{amount}</span>
    }
}
