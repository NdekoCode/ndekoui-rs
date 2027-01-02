use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MAX_MONTHS: i32 = 12;

const LABEL_EVERY: i32 = 2;

const TICKS: [usize; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

fn is_labelled_tick(tick: i32) -> bool {
    let remainder = tick % LABEL_EVERY;
    remainder == 0
}

fn look_when(is_set: bool, look: Look) -> Look {
    if is_set {
        return look;
    }
    Look::new()
}

pub struct Slider07 {
    key: Key,
}

component!(Slider07);
ndekoui_gpui::default_new!(Slider07);

#[allow(dead_code)]
impl Slider07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![5.0];
        let max_months_value = f64::from(MAX_MONTHS);
        let thumb_labels = vec!["Retention in months".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Retention in months"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        Slider::new()
                            .default_value(default_value)
                            .max(max_months_value)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .w_full()
                                    .items_start()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .children(TICKS.into_iter().map(|tick| {
                                let is_labelled = is_labelled_tick(tick as i32);
                                div()
                                    .id(tick)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_0()
                                            .flex_col()
                                            .items_center()
                                            .gap_1p5(),
                                    )
                                    .child(
                                        div().look(cn([
                                            Look::new()
                                                .bg(theme().muted_foreground.opacity(0.6))
                                                .h_1()
                                                .w_px(),
                                            look_when(!is_labelled, Look::new().h_0p5()),
                                        ])),
                                    )
                                    .when(is_labelled, |parent| {
                                        let label = div().look(Look::new().whitespace_nowrap());
                                        parent.child(label.child(tick.to_string()))
                                    })
                                    .into_any_element()
                            })),
                    ),
            )
    }
}
