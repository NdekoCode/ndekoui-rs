pub mod brand_mark;
pub mod data;
pub mod mobile_sheet;
pub mod nav_links;

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use self::brand_mark::FernpostMark;
use self::data::{DEFAULT_LINK_ID, NAV_LINKS};
use self::mobile_sheet::MobileSheet;
use self::nav_links::NavLinks;

pub struct Headers02 {
    key: Key,
}

component!(Headers02);
ndekoui_gpui::default_new!(Headers02);

#[allow(dead_code)]
impl Headers02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Headers02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_id = use_signal(window, cx, || DEFAULT_LINK_ID);
        let current = current_id();
        div()
            .look(Look::new().px_4().pt_4().sm(|look| look.px_6()))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .mx_auto()
                            .flex()
                            .h(rems(3.5))
                            .max_w(rems(56.0))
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
                            .child(FernpostMark::new())
                            .child("Fernpost"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().justify_center())
                            .child(
                                NavLinks::new(NAV_LINKS)
                                    .current_id(current)
                                    .on_navigate({ move |id: &'static str| current_id.set(id) }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .look(Look::new().hidden().md(|look| look.flex()))
                                    .variant(ButtonVariant::Ghost)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(Button::new().href("#").child("Start writing"))
                            .child(
                                MobileSheet::new(NAV_LINKS)
                                    .current_id(current)
                                    .on_navigate(move |id: &'static str| current_id.set(id)),
                            ),
                    ),
            )
    }
}
