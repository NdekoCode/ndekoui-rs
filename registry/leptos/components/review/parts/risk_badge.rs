//! The level of a risk as a word and a mark, as the review group's
//! `RiskBadge`.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleAlertIcon, ShieldCheckIcon, TriangleAlertIcon};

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

fn icon_of(risk: RiskLevel) -> AnyView {
    match risk {
        RiskLevel::Low => view! { <ShieldCheckIcon /> }.into_any(),
        RiskLevel::Medium => view! { <TriangleAlertIcon /> }.into_any(),
        RiskLevel::High => view! { <CircleAlertIcon /> }.into_any(),
    }
}

/// The level of a risk as a word and a mark, so colour never carries it
/// alone.
#[component]
pub fn RiskBadge(risk: RiskLevel, #[prop(optional)] class: &'static str) -> impl IntoView {
    let variant = variant_of(risk);
    let label = label_of(risk);
    view! {
        <Badge variant=variant class=class>
            {icon_of(risk)}
            {label}
        </Badge>
    }
}
