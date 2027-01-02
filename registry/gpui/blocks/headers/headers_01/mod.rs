pub mod brand_mark;
pub mod data;
pub mod desktop_nav;
pub mod mobile_menu;

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::collapsible::Collapsible;

use self::brand_mark::LoomboardMark;
use self::desktop_nav::DesktopNav;
use self::mobile_menu::{MobileMenuPanel, MobileMenuTrigger};

pub struct Headers01 {
    key: Key,
}

component!(Headers01);
ndekoui_gpui::default_new!(Headers01);

#[allow(dead_code)]
impl Headers01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Headers01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let open = is_open();
        let is_open_2 = is_open();
        let close_menu = {
            let is_open = is_open.clone();
            move |_| is_open.set(false)
        };
        div()
            .look(
                Look::new()
                    .px_4()
                    .sm(|look| look.px_6())
                    .lg(|look| look.px_8()),
            )
            .child(
                Collapsible::new()
                    .look(Look::new().mx_auto().max_w(rems(72.0)))
                    .open(open)
                    .on_open_change(move |value: bool| is_open.set(value))
                    .child(
                        div()
                            .look(Look::new().flex().h_16().items_center().gap_6())
                            .child(
                                html::anchor()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .rounded(theme().radius_md)
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .focus_visible(|look| {
                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                            }),
                                    )
                                    .href("#")
                                    .child(LoomboardMark::new())
                                    .child("Loomboard"),
                            )
                            .child(DesktopNav::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .ml_auto()
                                            .hidden()
                                            .items_center()
                                            .gap_1()
                                            .md(|look| look.flex()),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .href("#")
                                            .child("Sign in"),
                                    )
                                    .child(Button::new().href("#").child("Start free")),
                            )
                            .child(
                                div()
                                    .look(Look::new().ml_auto().md(|look| look.hidden()))
                                    .child(MobileMenuTrigger::new().is_open(is_open_2)),
                            ),
                    )
                    .child(MobileMenuPanel::new().on_navigate(close_menu)),
            )
    }
}
