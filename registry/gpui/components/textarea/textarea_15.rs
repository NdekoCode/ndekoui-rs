use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn inset_field_look() -> Look {
    Look::new()
        .relative()
        .w_full()
        .max_w_80()
        .rounded(theme().radius_md)
        .border_1()
        .border_color(transparent_black())
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::SHADOW | Moves::COLORS, 150, Curve::Default)
        .focus_within(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .has_data("aria-invalid", |look| {
            look.border_color(theme().destructive.opacity(0.6))
                .ring_color(theme().destructive.opacity(0.2))
        })
        .has_data("disabled", |look| {
            look.pointer_events_none().cursor_not_allowed().opacity(0.5)
        })
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
                .focus_within(|look| look.border_color(theme().foreground.opacity(0.25)))
                .has_data("aria-invalid", |look| {
                    look.ring_color(theme().destructive.opacity(0.4))
                })
        })
}

fn inset_textarea_look() -> Look {
    Look::new()
        .block()
        .using(|look, vars| look.max_h(vars.lh(12.0)))
        .min_h(rems(3.5))
        .w_full()
        .bg(transparent_black())
        .px_2p5()
        .pb_2()
        .text_base()
        .line_height(relative(1.5))
        .text_color(theme().foreground)
        .selection(|look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

pub struct Textarea15 {
    key: Key,
}

component!(Textarea15);
ndekoui_gpui::default_new!(Textarea15);

#[allow(dead_code)]
impl Textarea15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(inset_field_look())
            .child(
                html::label()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .block()
                            .px_2p5()
                            .pt_2()
                            .pb_0p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .r#for(id.clone())
                    .child("Shipping instructions"),
            )
            .child(
                html::textarea()
                    .look(inset_textarea_look())
                    .id(id)
                    .placeholder("Leave it with the front desk"),
            )
    }
}
