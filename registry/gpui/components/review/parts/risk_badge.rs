use ndekoui_gpui::icons::{CircleAlertIcon, ShieldCheckIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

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

fn icon_of(risk: RiskLevel) -> AnyElement {
    match risk {
        RiskLevel::Low => ShieldCheckIcon::new().into_any_element(),
        RiskLevel::Medium => TriangleAlertIcon::new().into_any_element(),
        RiskLevel::High => CircleAlertIcon::new().into_any_element(),
    }
}

pub struct RiskBadge {
    key: Key,
    risk: RiskLevel,
    look: Look,
}

component!(RiskBadge);

#[allow(dead_code)]
impl RiskBadge {
    #[track_caller]
    pub fn new(risk: RiskLevel) -> Self {
        Self {
            key: Key::here(),
            risk,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RiskBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { risk, look, .. } = self;

        let variant = variant_of(risk);
        let label = label_of(risk);
        Badge::new()
            .look(look)
            .variant(variant)
            .child(icon_of(risk))
            .child(label)
    }
}
