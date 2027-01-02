pub mod constellation;
pub mod data;

use gpui::Role;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::button::{Button, ButtonVariant};

use self::constellation::Constellation;
use self::data::{AREAS, SECTION};

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn all_brands() -> Vec<BrandSlug> {
    AREAS
        .iter()
        .flat_map(|area| area.brands.iter().copied())
        .collect::<Vec<BrandSlug>>()
}

fn tool_count_of(count: i32) -> String {
    if count == 1 {
        return "1 tool".to_string();
    }
    format!("{count} tools")
}

fn area_count_of(count: i32) -> String {
    if count == 1 {
        return "1 area".to_string();
    }
    format!("{count} areas")
}

fn lead() -> String {
    format!(
        "{} in {}. {}",
        tool_count_of(all_brands().len() as i32),
        area_count_of(AREAS.len() as i32),
        SECTION.description
    )
}

pub struct Integrations03 {
    key: Key,
}

component!(Integrations03);
ndekoui_gpui::default_new!(Integrations03);

#[allow(dead_code)]
impl Integrations03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Integrations03 {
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
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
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
                                    .child(lead()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_4().lg(|look| look.grid_cols(2)))
                            .role(Role::List)
                            .children(AREAS.iter().map(|area| {
                                div()
                                    .id(area.id)
                                    .look(cn([
                                        card_surface_look(),
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .p_1p5()
                                            .sm(|look| look.flex_row()),
                                    ]))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_1()
                                                    .flex_col()
                                                    .items_start()
                                                    .p_3p5()
                                                    .sm(|look| look.p_4()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .w_full()
                                                            .items_baseline()
                                                            .justify_between()
                                                            .gap_3(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_base()
                                                                    .line_height(rems(1.5))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .balance(),
                                                            )
                                                            .child(area.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .flex_shrink_0()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(tool_count_of(
                                                                area.brands.len() as i32,
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mt_2()
                                                            .text_sm()
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(area.description),
                                            )
                                            .child(
                                                div().look(Look::new().mt_auto().pt_4()).child(
                                                    Button::new()
                                                        .look(Look::new().h_auto().px_0())
                                                        .variant(ButtonVariant::Link)
                                                        .href("#")
                                                        .child(area.link_label)
                                                        .child(
                                                            ChevronRightIcon::new()
                                                                .look(Look::new().size_3p5()),
                                                        ),
                                                ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.025))
                                                    .flex()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_xl + px(-6.0))
                                                    .sm(|look| look.w(rems(15.0))),
                                            )
                                            .child(
                                                Constellation::new(area.brands)
                                                    .label(format!("{} tools", area.title)),
                                            ),
                                    )
                            })),
                    ),
            )
    }
}
