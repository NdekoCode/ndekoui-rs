use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    Icon, LaptopIcon, LoaderCircleIcon, LogOutIcon, MonitorIcon, SmartphoneIcon, TabletIcon,
};

use crate::components::auth_kit_33::parts::account_kit::{
    AccountPanel, ICON_TILE, ROW, RowText, glyph,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;

const REVOKE_MS: u64 = 900;

#[derive(Clone, Copy)]
struct Session {
    icon: Icon,
    name: &'static str,
    line: &'static str,
}

const SESSIONS: [Session; 4] = [
    Session {
        icon: MonitorIcon,
        name: "Desktop app on Windows",
        line: "Porto, Portugal. Active 20 minutes ago",
    },
    Session {
        icon: SmartphoneIcon,
        name: "Halden on a phone",
        line: "Porto, Portugal. Active yesterday",
    },
    Session {
        icon: TabletIcon,
        name: "Browser on a tablet",
        line: "Lisbon, Portugal. Active on 14 December",
    },
    Session {
        icon: LaptopIcon,
        name: "Browser on an old laptop",
        line: "Ghent, Belgium. Active on 2 November",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Open,
    Revoking,
    Revoked,
}

type Accesses = [Access; SESSIONS.len()];

fn open_count_of(accesses: &Accesses) -> usize {
    let open = accesses.iter().filter(|access| **access != Access::Revoked);
    open.count()
}

fn is_busy(accesses: &Accesses) -> bool {
    accesses.contains(&Access::Revoking)
}

fn all_revoking(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Open => Access::Revoking,
        other => other,
    })
}

fn all_settled(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Revoking => Access::Revoked,
        other => other,
    })
}

fn summary_of(open: usize) -> String {
    if open == 0 {
        return "Only this device is signed in".to_string();
    }
    let others = count_of(open, "other device", None);
    format!("This device and {others}")
}

#[component]
fn SessionRow(index: usize, access: Access, on_revoke: EventHandler<usize>) -> Element {
    let session = SESSIONS[index];
    let is_revoking = access == Access::Revoking;
    rsx! {
        li {
            Fold { open: access != Access::Revoked,
                div { class: ROW,
                    span { class: ICON_TILE, {glyph(session.icon, "size-4")} }
                    RowText { title: session.name, line: session.line }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        disabled: is_revoking,
                        aria_label: "Sign out {session.name}",
                        onclick: move |_| on_revoke.call(index),
                        if is_revoking {
                            LoaderCircleIcon { class: "size-3.5 animate-spin" }
                        }
                        "Sign out"
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit33() -> Element {
    let mut accesses = use_signal(|| [Access::Open; SESSIONS.len()]);
    let timeouts = use_timeouts();
    let current = accesses();
    let open = open_count_of(&current);
    let settle = move || {
        let next = all_settled(*accesses.peek());
        accesses.set(next);
    };
    let revoke = move |index: usize| {
        accesses.write()[index] = Access::Revoking;
        timeouts.schedule(settle, REVOKE_MS);
    };
    let revoke_all = move |_: MouseEvent| {
        let next = all_revoking(*accesses.peek());
        accesses.set(next);
        timeouts.schedule(settle, REVOKE_MS);
    };

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Active devices",
            line: summary_of(open),
            action: rsx! {
                if open > 0 {
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        disabled: is_busy(&current),
                        onclick: revoke_all,
                        LogOutIcon { class: "size-3.5" }
                        "Sign out everywhere else"
                    }
                }
            },
            div { class: cn(&[ROW, "bg-primary/[0.05]"]),
                span { class: ICON_TILE,
                    LaptopIcon {}
                }
                RowText { title: "Browser on a laptop", line: "Porto, Portugal. Active now" }
                Badge { variant: BadgeVariant::Success, "This device" }
            }
            ul { class: "flex flex-col",
                for index in 0..SESSIONS.len() {
                    SessionRow {
                        key: "{index}",
                        index,
                        access: current[index],
                        on_revoke: revoke,
                    }
                }
            }
            p { "aria-live": "polite", class: "text-muted-foreground px-4 py-3 text-xs text-pretty sm:px-5",
                if open == 0 {
                    "Every other device has to sign in again."
                } else {
                    "If you do not recognise a device, sign it out and change your password."
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
