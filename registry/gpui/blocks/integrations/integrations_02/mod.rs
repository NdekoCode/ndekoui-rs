pub mod data;
pub mod fernhollow_mark;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;
use crate::components::lib::brand_logos::BrandLogo;
use crate::components::ui::button::{Button, ButtonSize};

use self::data::{ROWS, SECTION};
use self::fernhollow_mark::FernhollowMark;

const TILE_GAP: f64 = 16.0;

fn hub_style_look() -> Look {
    Look::new().var("gem", theme().primary)
}

fn tool_list() -> String {
    let mut names = Vec::new();
    for row in ROWS {
        for brand in row.brands {
            let mark = brand.brand();
            names.push(mark.title);
        }
    }
    let joined = names.join(", ");
    format!("Works with {joined}")
}

pub struct Integrations02 {
    key: Key,
}

component!(Integrations02);
ndekoui_gpui::default_new!(Integrations02);

#[allow(dead_code)]
impl Integrations02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Integrations02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let tools = tool_list();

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
                            .flex()
                            .max_w(rems(64.0))
                            .flex_col()
                            .items_center(),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().w_full().max_w(rems(48.0)))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .mask_fade(Edge::Left, relative(0.0), relative(0.2))
                                            .mask_fade(Edge::Right, relative(0.0), relative(0.2)),
                                    )
                                    .data("aria-hidden", true)
                                    .children(ROWS.iter().map(|row| {
                                        InfiniteSlider::new()
                                            .key(row.id)
                                            .gap(TILE_GAP)
                                            .speed(row.speed)
                                            .reverse(row.reverse)
                                            .children(row.brands.iter().copied().map(|brand| {
                                                div()
                                                    .id(format!("{brand:?}"))
                                                    .look(
                                                        Look::new()
                                                            .keycap_3d()
                                                            .flex()
                                                            .size(rems(3.5))
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(theme().radius_lg)
                                                            .sm(|look| look.size_16()),
                                                    )
                                                    .child(
                                                        BrandLogo::new()
                                                            .look(
                                                                Look::new()
                                                                    .size_7()
                                                                    .sm(|look| look.size_8()),
                                                            )
                                                            .brand(brand),
                                                    )
                                            }))
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .absolute()
                                            .inset_0()
                                            .flex()
                                            .items_center()
                                            .justify_center(),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .surface_raised()
                                                    .rounded(theme().radius_2xl)
                                                    .p_1p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        hub_style_look(),
                                                        Look::new()
                                                            .using(|look, vars| {
                                                                look.gem_plate(vars.color_or(
                                                                    "gem",
                                                                    vars.current(),
                                                                ))
                                                            })
                                                            .flex()
                                                            .size_16()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(theme().radius_2xl + px(-6.0))
                                                            .sm(|look| look.size(rems(4.5))),
                                                    ]))
                                                    .child(
                                                        FernhollowMark::new().look(
                                                            Look::new()
                                                                .size_8()
                                                                .sm(|look| look.size_9()),
                                                        ),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_10()
                                    .flex()
                                    .max_w(rems(36.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .text_center()
                                    .sm(|look| look.mt(rems(3.5))),
                            )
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
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            )
                            .child(div().look(Look::new().sr_only()).child(tools))
                            .child(
                                Button::new()
                                    .look(Look::new().mt_3())
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child(SECTION.action)
                                    .child(ArrowRightIcon::new()),
                            ),
                    ),
            )
    }
}
