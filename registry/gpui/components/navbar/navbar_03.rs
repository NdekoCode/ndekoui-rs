use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavIndicator, NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Home",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Features",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Pricing",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "About",
        icon: None,
    },
];

pub struct Navbar03 {
    key: Key,
}

component!(Navbar03);
ndekoui_gpui::default_new!(Navbar03);

#[allow(dead_code)]
impl Navbar03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (active_label, navigate) = use_active_link(window, cx, "Home");
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(Look::new().flex().h_16().justify_between().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().md(|look| look.hidden()),
                                    )
                                    .child(
                                        MobileNav::new().look(Look::new().w(rems(9.0))).child(
                                            MobileNavLinks::new(&LINKS)
                                                .active_label(active_label())
                                                .on_navigate(navigate),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_6())
                                    .child(LogoLink::new())
                                    .child(
                                        NavLinks::new(&LINKS)
                                            .look(Look::new().max_md(|look| look.hidden()))
                                            .active_label(active_label())
                                            .on_navigate(navigate)
                                            .indicator(NavIndicator::Underline),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(Button::new().href("#").child("Get started")),
                    ),
            )
    }
}
