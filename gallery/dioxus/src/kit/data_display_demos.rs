//! The demos of the data display group, as
//! `app/kit/_demos/data-display-demos.tsx` draws them in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::{Kbd, KbdGroup};

struct BadgeSample {
    label: &'static str,
    variant: BadgeVariant,
}

const BADGES: [BadgeSample; 7] = [
    BadgeSample {
        label: "New",
        variant: BadgeVariant::Default,
    },
    BadgeSample {
        label: "Draft",
        variant: BadgeVariant::Secondary,
    },
    BadgeSample {
        label: "Archived",
        variant: BadgeVariant::Outline,
    },
    BadgeSample {
        label: "Paid",
        variant: BadgeVariant::Success,
    },
    BadgeSample {
        label: "Due soon",
        variant: BadgeVariant::Warning,
    },
    BadgeSample {
        label: "In review",
        variant: BadgeVariant::Info,
    },
    BadgeSample {
        label: "Overdue",
        variant: BadgeVariant::Destructive,
    },
];

struct Label {
    name: &'static str,
    color: &'static str,
}

const LABELS: [Label; 5] = [
    Label {
        name: "Design",
        color: "var(--primary)",
    },
    Label {
        name: "Bug",
        color: "var(--destructive)",
    },
    Label {
        name: "Ready",
        color: "var(--success)",
    },
    Label {
        name: "Waiting",
        color: "var(--warning)",
    },
    Label {
        name: "Docs",
        color: "var(--info)",
    },
];

struct Shortcut {
    action: &'static str,
    keys: &'static [&'static str],
}

const SHORTCUTS: [Shortcut; 3] = [
    Shortcut {
        action: "Search",
        keys: &["⌘", "K"],
    },
    Shortcut {
        action: "New task",
        keys: &["C"],
    },
    Shortcut {
        action: "Send a comment",
        keys: &["⌘", "Enter"],
    },
];

/// Each of the seven variants, on a status it suits.
#[component]
pub fn BadgeDemo() -> Element {
    rsx! {
        div { class: "flex max-w-64 flex-wrap items-center justify-center gap-2",
            for badge in BADGES.iter() {
                Badge { key: "{badge.label}", variant: badge.variant, "{badge.label}" }
            }
        }
    }
}

/// Five labels, each in the colour of a theme token.
#[component]
pub fn ChipDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-2",
            for label in LABELS.iter() {
                Chip { key: "{label.name}", color: label.color, "{label.name}" }
            }
        }
    }
}

/// Three shortcuts, each with its keys.
#[component]
pub fn KbdDemo() -> Element {
    rsx! {
        dl { class: "grid grid-cols-[1fr_auto] items-center gap-x-10 gap-y-3 text-[13px]",
            for shortcut in SHORTCUTS.iter() {
                div { key: "{shortcut.action}", class: "contents",
                    dt { class: "text-muted-foreground", "{shortcut.action}" }
                    dd {
                        KbdGroup {
                            for key in shortcut.keys.iter() {
                                Kbd { key: "{key}", "{key}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
