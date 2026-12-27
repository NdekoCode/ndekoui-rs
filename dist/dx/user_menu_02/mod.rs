use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, TimerIcon, XIcon};

use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::user_menu_02::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

struct Status {
    id: &'static str,
    label: &'static str,
    dot: &'static str,
}

static STATUSES: [Status; 4] = [
    Status {
        id: "available",
        label: "Available",
        dot: "bg-success",
    },
    Status {
        id: "meeting",
        label: "In a meeting",
        dot: "bg-warning",
    },
    Status {
        id: "focus",
        label: "Focusing",
        dot: "bg-info",
    },
    Status {
        id: "away",
        label: "Away",
        dot: "bg-muted-foreground/60",
    },
];

struct Expiry {
    id: &'static str,
    label: &'static str,
    until: &'static str,
}

static EXPIRIES: [Expiry; 4] = [
    Expiry {
        id: "half-hour",
        label: "In 30 minutes",
        until: "for 30 minutes",
    },
    Expiry {
        id: "hour",
        label: "In 1 hour",
        until: "for 1 hour",
    },
    Expiry {
        id: "today",
        label: "At the end of the day",
        until: "until tonight",
    },
    Expiry {
        id: "never",
        label: "Never",
        until: "",
    },
];

const DOT: &str = "size-2 shrink-0 rounded-full";

const FACE_DOT: &str = "ring-card absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150";

fn status_of(id: &str) -> &'static Status {
    let found = STATUSES.iter().find(|status| status.id == id);
    found.unwrap_or(&STATUSES[0])
}

fn expiry_of(id: &str) -> &'static Expiry {
    let found = EXPIRIES.iter().find(|expiry| expiry.id == id);
    found.unwrap_or(&EXPIRIES[3])
}

fn hint_of(status_id: &str, expiry_id: &str) -> String {
    let status = status_of(status_id);
    let expiry = expiry_of(expiry_id);
    let has_end = !expiry.until.is_empty();
    let is_default = status.id == STATUSES[0].id;
    let shows_end = has_end && !is_default;
    if !shows_end {
        return status.label.to_string();
    }
    format!("{} {}", status.label, expiry.until)
}

#[component]
pub fn UserMenu02() -> Element {
    let mut status = use_signal(|| "meeting".to_string());
    let mut expiry = use_signal(|| "hour".to_string());
    let hint = hint_of(&status(), &expiry());
    let is_default = status() == STATUSES[0].id;
    let face_dot = cn(&[FACE_DOT, status_of(&status()).dot]);
    rsx! {
        FaceStage {
            DropdownMenu {
                DropdownMenuTrigger { class: FACE_TRIGGER,
                    Face { name: "Ilan Brook", hint: hint.clone(),
                        span { class: face_dot }
                    }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                DropdownMenuContent { class: "w-61",
                    DropdownMenuLabel { "Status" }
                    DropdownMenuRadioGroup { value: status(), on_value_change: move |next: String| status.set(next),
                        for option in STATUSES.iter() {
                            DropdownMenuRadioItem { key: "{option.id}", value: option.id,
                                span { class: cn(&[DOT, option.dot]) }
                                "{option.label}"
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { disabled: is_default,
                            TimerIcon {}
                            "Clear it"
                        }
                        DropdownMenuSubContent { class: "w-48",
                            DropdownMenuRadioGroup { value: expiry(), on_value_change: move |next: String| expiry.set(next),
                                for option in EXPIRIES.iter() {
                                    DropdownMenuRadioItem { key: "{option.id}", value: option.id, "{option.label}" }
                                }
                            }
                        }
                    }
                    DropdownMenuItem {
                        disabled: is_default,
                        onclick: move |_| status.set(STATUSES[0].id.to_string()),
                        XIcon {}
                        "Clear now"
                    }
                }
            }
            LiveRegion { message: hint }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
