pub mod data;
pub mod headline;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::data::{HERO, TOKENS};
use self::headline::{Headline, delay_of, landing_look};

fn display_look() -> Look {
    Look::new()
        .text_size(rems(2.75))
        .line_height(relative(1.04))
        .font_weight(FontWeight::SEMIBOLD)
        .tracking(-0.03)
        .balance()
        .at_container(px(672.0), |look| look.text_size(rems(4.5)))
        .at_container(px(1024.0), |look| {
            look.text_size(rems(6.0)).line_height(relative(1.02))
        })
}

pub struct Heroes11 {
    key: Key,
}

component!(Heroes11);
ndekoui_gpui::default_new!(Heroes11);

#[allow(dead_code)]
impl Heroes11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let last_index = TOKENS.len();
        let lead_index = last_index + 1;
        let actions_index = last_index + 2;
        let look = cn([display_look(), Look::new().max_w(rems(64.0))]);
        let style = delay_of(lead_index as i32);
        let look_2 = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .max_w(rems(36.0))
                .text_base()
                .line_height(rems(1.5))
                .at_container(px(672.0), |look| look.text_lg().line_height(rems(1.75))),
            landing_look(),
        ]);
        let style_2 = delay_of(actions_index as i32);
        let look_3 = cn([
            Look::new().flex().flex_wrap().justify_center().gap_2(),
            landing_look(),
        ]);
        div().look(Look::new().container()).child(
            div()
                .look(Look::new().relative())
                .child(Wash::new().look(Look::new().h(rems(30.0))))
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(72.0))
                                .flex_col()
                                .items_center()
                                .gap_8()
                                .px_4()
                                .py_16()
                                .text_center()
                                .at_container(px(672.0), |look| look.gap_10().px_6().py(rems(7.0))),
                        )
                        .child(div().look(look).children(Headline::new().roots(window, cx)))
                        .child(div().look(cn([style, look_2])).child(HERO.description))
                        .child(
                            div()
                                .look(cn([style_2, look_3]))
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Lg)
                                        .href("#")
                                        .child(HERO.primary_action)
                                        .child(ArrowRightIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Lg)
                                        .variant(ButtonVariant::Outline)
                                        .href("#")
                                        .child(HERO.secondary_action),
                                ),
                        ),
                ),
        )
    }
}
