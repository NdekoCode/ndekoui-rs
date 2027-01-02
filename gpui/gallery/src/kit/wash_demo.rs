use ndekoui_gpui::prelude::*;

use crate::components::ui::switch::Switch;
use crate::components::ui::wash::{Wash, WashShape};

fn run_word_of(is_running: bool) -> &'static str {
    if is_running {
        return "is running";
    }
    "is idle"
}

pub struct WashDemo {
    key: Key,
}

component!(WashDemo);
ndekoui_gpui::default_new!(WashDemo);

#[allow(dead_code)]
impl WashDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WashDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let running = is_running();
        let run_word = run_word_of(running);

        div()
            .look(Look::new().flex().w_full().max_w_96().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .relative()
                            .rounded(theme().radius_xl)
                            .p_4(),
                    )
                    .child(Wash::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Team plan"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("The one featured card of a pricing table"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_6()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child("29 EUR"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .relative()
                            .flex()
                            .h_10()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .px_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        Wash::new()
                            .shape(WashShape::Bar)
                            .color(theme().info)
                            .is_shown(running),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(format!("Researcher {run_word}")),
                    )
                    .child(
                        Switch::new()
                            .checked(running)
                            .on_checked_change(move |checked: bool| is_running.set(checked))
                            .aria_label("Researcher is running"),
                    ),
            )
    }
}
