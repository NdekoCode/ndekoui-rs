use ndekoui_gpui::input::Input as InputPrimitive;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};

fn group_look() -> Look {
    Look::new()
        .w_full()
        .min_w_0()
        .rounded(theme().radius_md)
        .border_1()
        .border_color(transparent_black())
        .bg(theme().card)
        .text_base()
        .line_height(rems(1.5))
        .text_color(theme().foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .flex()
        .h_8()
        .items_stretch()
        .overflow_hidden()
        .selection(|look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .focus_within(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .focus_visible(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .disabled(|look| look.pointer_events_none().cursor_not_allowed().opacity(0.5))
        .when_data("aria-invalid", |look| {
            look.border_color(theme().destructive.opacity(0.6))
                .ring_color(theme().destructive.opacity(0.2))
        })
        .when_data("invalid", |look| {
            look.border_color(theme().destructive.opacity(0.6))
                .ring_color(theme().destructive.opacity(0.2))
        })
        .md(|look| look.text_size(px(13.0)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
                .focus_within(|look| look.border_color(theme().foreground.opacity(0.25)))
                .focus_visible(|look| {
                    look.border_color(theme().foreground.opacity(0.25))
                        .ring_color(theme().ring.opacity(0.25))
                })
                .when_data("aria-invalid", |look| {
                    look.ring_color(theme().destructive.opacity(0.4))
                })
                .when_data("invalid", |look| {
                    look.ring_color(theme().destructive.opacity(0.4))
                })
        })
}

fn bare_input_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .px_2p5()
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

fn separator_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.12))
        .w(theme().hairline)
        .flex_shrink_0()
        .dark(|look| look.bg(theme().foreground.opacity(0.15)))
}

pub struct Input16 {
    key: Key,
}

component!(Input16);
ndekoui_gpui::default_new!(Input16);

#[allow(dead_code)]
impl Input16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input16 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([bare_input_look(), Look::new().pl_6().tabular()]);
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Price"))
            .child(
                div()
                    .look(group_look())
                    .child(
                        div()
                            .look(Look::new().relative().flex().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pointer_events_none()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .left_0()
                                            .flex()
                                            .items_center()
                                            .pl_2p5()
                                            .select_none(),
                                    )
                                    .child("€"),
                            )
                            .child(InputPrimitive::new().look(look).placeholder("0.00")),
                    )
                    .child(div().look(separator_look()).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .px_2p5()
                                    .select_none(),
                            )
                            .child("EUR"),
                    ),
            )
    }
}
