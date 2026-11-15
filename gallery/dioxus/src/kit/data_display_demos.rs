//! The demos of the data display group, as
//! `app/kit/_demos/data-display-demos.tsx` draws them in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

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
