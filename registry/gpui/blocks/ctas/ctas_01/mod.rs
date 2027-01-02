pub mod data;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use self::data::BAND;

pub struct Ctas01 {
    key: Key,
}

component!(Ctas01);
ndekoui_gpui::default_new!(Ctas01);

#[allow(dead_code)]
impl Ctas01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Ctas01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_12()
                    .sm(|look| look.px_6().py_16())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .surface_brand()
                            .relative()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .items_start()
                            .gap_6()
                            .rounded(theme().radius_2xl)
                            .p_6()
                            .sm(|look| look.p_10())
                            .md(|look| look.flex_row().items_center().justify_between().gap_10()),
                    )
                    .child(Wash::new())
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(36.0)).flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(BAND.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(BAND.description),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().flex_shrink_0())
                            .size(ButtonSize::Lg)
                            .href("#")
                            .child(BAND.action)
                            .child(ArrowRightIcon::new()),
                    ),
            )
    }
}
