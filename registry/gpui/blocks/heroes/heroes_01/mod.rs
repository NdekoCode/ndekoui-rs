pub mod data;

use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;

pub struct Heroes01 {
    key: Key,
}

component!(Heroes01);
ndekoui_gpui::default_new!(Heroes01);

#[allow(dead_code)]
impl Heroes01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .max_w(rems(72.0))
                            .gap_8()
                            .md(|look| look.grid_cols(2).items_end().gap_12()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_start().gap_5())
                            .child(
                                html::anchor()
                                    .look(
                                        Look::new()
                                            .bg(theme().card)
                                            .ring(theme().hairline, theme().border)
                                            .flex()
                                            .max_w_full()
                                            .items_center()
                                            .gap_2()
                                            .rounded_full()
                                            .py_1()
                                            .pl_1()
                                            .pr_3()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .shadow_css(&[BoxShadow::new(
                                                px(0.0),
                                                px(1.0),
                                                black().opacity(0.04),
                                            )
                                            .blur_radius(px(2.0))])
                                            .transition(
                                                Moves::COLORS | Moves::MOVE,
                                                150,
                                                Curve::OutStrong,
                                            )
                                            .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                                            .focus_visible(|look| {
                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                            })
                                            .active(|look| look.scale(0.97))
                                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                                    )
                                    .href(HERO.announcement.href)
                                    .child(
                                        Badge::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .rounded_full(),
                                            )
                                            .variant(BadgeVariant::Secondary)
                                            .child(HERO.announcement.label),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate())
                                            .child(HERO.announcement.text),
                                    )
                                    .child(
                                        ChevronRightIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_3p5()
                                                .flex_shrink_0(),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(rems(2.25))
                                            .line_height(rems(2.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| {
                                                look.text_size(rems(3.0)).line_height(relative(1.0))
                                            }),
                                    )
                                    .child(HERO.title),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_6()
                                    .md(|look| look.pb_1p5()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .max_w(rems(28.0))
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(HERO.description),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_2())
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
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(HERO.note),
                            ),
                    ),
            )
    }
}
