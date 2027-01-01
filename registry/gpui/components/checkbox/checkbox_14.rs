use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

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

pub struct Checkbox14 {
    key: Key,
}

component!(Checkbox14);
ndekoui_gpui::default_new!(Checkbox14);

#[allow(dead_code)]
impl Checkbox14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(choice_card_look())
            .child(
                Checkbox::new()
                    .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                    .id(id.clone()),
            )
            .child(
                div()
                    .look(Look::new().grid().flex_grow_1().gap_1p5())
                    .child(
                        Label::new().r#for(id).child("Auto-archive").child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("(Recommended)"),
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
                            .child("Moves finished tasks off the board after 14 days."),
                    ),
            )
    }
}
