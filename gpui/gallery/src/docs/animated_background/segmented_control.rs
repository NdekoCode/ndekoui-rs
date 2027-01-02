use ndekoui_gpui::motion::{CubicBezier, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_background::{
    AnimatedBackground, AnimatedBackgroundItem, AnimatedBackgroundItemAs,
};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRAVEL: Transition = Transition::tween(0.2, EASE_IN_OUT_STRONG);

const VIEWS: [&str; 4] = ["Day", "Week", "Month", "Year"];

pub struct SegmentedControl {
    key: Key,
}

component!(SegmentedControl);
ndekoui_gpui::default_new!(SegmentedControl);

#[allow(dead_code)]
impl SegmentedControl {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .rounded(theme().radius_lg)
                    .p_0p5(),
            )
            .child(
                AnimatedBackground::new()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().foreground.opacity(0.1))
                            .rounded(theme().radius_md)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08))
                                .blur_radius(px(2.0))])
                            .dark(|look| {
                                look.bg(theme().foreground.opacity(0.09))
                                    .ring_color(theme().foreground.opacity(0.15))
                            }),
                    )
                    .default_value("Day")
                    .transition(TRAVEL)
                    .children(VIEWS.into_iter().map(|label| {
                        AnimatedBackgroundItem::new()
                            .key(label)
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .flex()
                                    .h_7()
                                    .w_20()
                                    .items_center()
                                    .justify_center()
                                    .text_center()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .transition(Moves::MOVE, 150, Curve::Default)
                                    .active(|look| look.scale(0.98)),
                            )
                            .id(label)
                            .r#as(AnimatedBackgroundItemAs::Button)
                            .aria_label(format!("{label} view"))
                            .child(label)
                    })),
            )
    }
}
