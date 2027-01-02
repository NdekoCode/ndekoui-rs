use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

fn choice_card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_start()
        .gap_2()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
}

struct MastercardMark {
    key: Key,
}

component!(MastercardMark);

impl MastercardMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MastercardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().foreground)
                    .flex()
                    .h_6()
                    .w_8()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_sm),
            )
            .data("aria-hidden", true)
            .child(
                paint::vector(24.0, 15.0)
                    .look(cn([
                        Look::new().using(|look, vars| look.fill(vars.current())),
                        Look::new().h(px(12.5)),
                        Look::new().w(px(20.0)),
                    ]))
                    .shape(paint::circle(7.5, 7.5, 7.5).attribute("fill-opacity", "0.85"))
                    .shape(paint::circle(16.5, 7.5, 7.5).attribute("fill-opacity", "0.45")),
            )
    }
}

pub struct Switch16 {
    key: Key,
}

component!(Switch16);
ndekoui_gpui::default_new!(Switch16);

#[allow(dead_code)]
impl Switch16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(choice_card_look())
            .child(
                Switch::new()
                    .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                    .id(id.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_grow_1().items_start().gap_3())
                    .child(MastercardMark::new())
                    .child(
                        div()
                            .look(Look::new().grid().flex_grow_1().gap_1p5())
                            .child(
                                Label::new()
                                    .r#for(id)
                                    .child("Mastercard ending in 8821")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(relative(1.0))
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child("(Expires 09/28)"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Charge this card when the plan renews."),
                            ),
                    ),
            )
    }
}
