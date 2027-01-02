use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::badge::{BadgeVariant, badge_variants};

pub struct Badge05 {
    key: Key,
}

component!(Badge05);
ndekoui_gpui::default_new!(Badge05);

#[allow(dead_code)]
impl Badge05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            badge_variants(BadgeVariant::Default),
            cn([
                Look::new()
                    .transition(Moves::COLORS, 150, Curve::Default)
                    .hover(|look| look.bg(theme().primary.opacity(0.15))),
                focus_ring(),
            ]),
        ]);
        html::anchor().look(look).href("#").child("Changelog")
    }
}
