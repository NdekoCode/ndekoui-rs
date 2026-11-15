//! The demos of the data display group, as
//! `app/kit/_demos/data-display-demos.tsx` draws them in ndekoui.

use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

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
