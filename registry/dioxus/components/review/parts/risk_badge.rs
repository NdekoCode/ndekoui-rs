//! The level of a risk as a word and a mark, as the review group's
//! `RiskBadge`.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleAlertIcon, ShieldCheckIcon, TriangleAlertIcon};

use crate::components::lib::agent_run::RiskLevel;
use crate::components::ui::badge::{Badge, BadgeVariant};

fn label_of(risk: RiskLevel) -> &'static str {
    match risk {
        RiskLevel::Low => "Low risk",
        RiskLevel::Medium => "Medium risk",
        RiskLevel::High => "High risk",
    }
}

fn variant_of(risk: RiskLevel) -> BadgeVariant {
    match risk {
        RiskLevel::Low => BadgeVariant::Success,
        RiskLevel::Medium => BadgeVariant::Warning,
        RiskLevel::High => BadgeVariant::Destructive,
    }
}

fn icon_of(risk: RiskLevel) -> Element {
    match risk {
        RiskLevel::Low => rsx! {
            ShieldCheckIcon {}
        },
        RiskLevel::Medium => rsx! {
            TriangleAlertIcon {}
        },
        RiskLevel::High => rsx! {
            CircleAlertIcon {}
        },
    }
}

/// The level of a risk as a word and a mark, so colour never carries it
/// alone.
#[component]
pub fn RiskBadge(risk: RiskLevel, #[props(default)] class: &'static str) -> Element {
    let variant = variant_of(risk);
    let label = label_of(risk);
    rsx! {
        Badge { variant, class,
            {icon_of(risk)}
            "{label}"
        }
    }
}
