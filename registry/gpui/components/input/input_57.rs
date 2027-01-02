use gpui::Role;
use ndekoui_gpui::input::Input as InputPrimitive;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;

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

fn number_input_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .px_2p5()
        .tabular()
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

pub struct Input57 {
    key: Key,
}

component!(Input57);
ndekoui_gpui::default_new!(Input57);

#[allow(dead_code)]
impl Input57 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input57 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label_id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .role(Role::Group)
            .child(Label::new().id(label_id).child("Price range"))
            .child(
                div()
                    .look(group_look())
                    .child(
                        InputPrimitive::new()
                            .look(number_input_look())
                            .r#type("number")
                            .placeholder("From")
                            .aria_label("Minimum price"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.12))
                                    .w(theme().hairline)
                                    .flex_shrink_0()
                                    .dark(|look| look.bg(theme().foreground.opacity(0.15))),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(
                        InputPrimitive::new()
                            .look(number_input_look())
                            .r#type("number")
                            .placeholder("To")
                            .aria_label("Maximum price"),
                    ),
            )
    }
}
