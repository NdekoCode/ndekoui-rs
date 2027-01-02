use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::brand_mark::TallypotMark;
use super::data::{BRAND, HEADER, NAV_LINKS};
use super::mobile_sheet::MobileSheet;
use super::nav_links::NavLinks;
use super::section_link::follow_section;

pub struct SiteHeader {
    key: Key,
}

component!(SiteHeader);
ndekoui_gpui::default_new!(SiteHeader);

#[allow(dead_code)]
impl SiteHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SiteHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .pt_4()
                    .at_container(px(384.0), |look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .mx_auto()
                            .flex()
                            .h(rems(3.5))
                            .max_w(rems(72.0))
                            .items_center()
                            .gap_3()
                            .rounded_full()
                            .pl_4()
                            .pr_2()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))])
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .child(
                        html::anchor()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded_full()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .href("#")
                            .aria_current("page")
                            .child(TallypotMark::new())
                            .child(BRAND.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .flex_1()
                                    .justify_center()
                                    .at_container(px(768.0), |look| look.flex()),
                            )
                            .child(NavLinks::new(NAV_LINKS)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .at_container(px(768.0), |look| look.ml_0()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .href(HEADER.action_href)
                                    .on_click(|_| follow_section(HEADER.action_href))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .at_container(px(384.0), |look| look.hidden()),
                                            )
                                            .child(HEADER.short_action),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .at_container(px(384.0), |look| look.block()),
                                            )
                                            .child(HEADER.action),
                                    ),
                            )
                            .child(MobileSheet::new(NAV_LINKS)),
                    ),
            )
    }
}
