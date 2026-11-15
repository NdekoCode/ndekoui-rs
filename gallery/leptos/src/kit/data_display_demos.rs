//! The demos of the data display group, as
//! `app/kit/_demos/data-display-demos.tsx` draws them in ndekoui.

use leptos::prelude::*;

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

fn badge_of(badge: &BadgeSample) -> impl IntoView + use<> {
    let variant = badge.variant;
    let label = badge.label;
    view! { <Badge variant>{label}</Badge> }
}

fn chip_of(label: &Label) -> impl IntoView + use<> {
    let color = label.color;
    let name = label.name;
    view! { <Chip color>{name}</Chip> }
}

fn key_of(key: &&'static str) -> impl IntoView + use<> {
    let name = *key;
    view! { <Kbd>{name}</Kbd> }
}

fn shortcut_row_of(shortcut: &Shortcut) -> impl IntoView + use<> {
    let action = shortcut.action;
    let keys = shortcut.keys.iter().map(key_of);
    let keys = keys.collect_view();
    view! {
        <div class="contents">
            <dt class="text-muted-foreground">{action}</dt>
            <dd>
                <KbdGroup>{keys}</KbdGroup>
            </dd>
        </div>
    }
}

/// Each of the seven variants, on a status it suits.
#[component]
pub fn BadgeDemo() -> impl IntoView {
    let badges = BADGES.iter().map(badge_of);
    let badges = badges.collect_view();
    view! { <div class="flex max-w-64 flex-wrap items-center justify-center gap-2">{badges}</div> }
}

/// Five labels, each in the colour of a theme token.
#[component]
pub fn ChipDemo() -> impl IntoView {
    let chips = LABELS.iter().map(chip_of);
    let chips = chips.collect_view();
    view! { <div class="flex flex-wrap items-center justify-center gap-2">{chips}</div> }
}

/// Three shortcuts, each with its keys.
#[component]
pub fn KbdDemo() -> impl IntoView {
    let rows = SHORTCUTS.iter().map(shortcut_row_of);
    let rows = rows.collect_view();
    view! {
        <dl class="grid grid-cols-[1fr_auto] items-center gap-x-10 gap-y-3 text-[13px]">{rows}</dl>
    }
}
