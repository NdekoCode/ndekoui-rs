use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const SCORES: [&str; 6] = ["0", "1", "2", "3", "4", "5"];

fn score_segment_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_8()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .bg(theme().card)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .tabular()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::SHADOW | Moves::COLORS, 150, Curve::Default)
        .first(|look| look.rounded_l_full())
        .last(|look| look.rounded_r_full())
        .has_data("checked", |look| {
            look.z(10)
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.45))
        })
        .has_focus_visible(|look| look.z(10).ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Radio18 {
    key: Key,
}

component!(Radio18);
ndekoui_gpui::default_new!(Radio18);

#[allow(dead_code)]
impl Radio18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio18 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("How likely are you to recommend us?"),
            )
            .child(
                RadioGroup::new()
                    .look(
                        Look::new()
                            .flex()
                            .gap_0()
                            .children_look(|look| look.not_first(|look| look.ml_neg_px())),
                    )
                    .children(SCORES.into_iter().map(|score| {
                        html::label()
                            .key(score)
                            .look(score_segment_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(score),
                            )
                            .child(score)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().child("Not likely"))
                    .child(div().child("Very likely")),
            )
    }
}
