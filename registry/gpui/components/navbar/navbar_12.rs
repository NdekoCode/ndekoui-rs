use ndekoui_gpui::icons::{HouseIcon, InboxIcon, SparklesIcon, ZapIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Home",
        icon: Some(HouseIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Inbox",
        icon: Some(InboxIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Insights",
        icon: Some(ZapIcon),
    },
];

pub struct Navbar12 {
    key: Key,
}

component!(Navbar12);
ndekoui_gpui::default_new!(Navbar12);

#[allow(dead_code)]
impl Navbar12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar12 {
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
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().items_center().gap_2())
                            .child(
                                MobileNav::new().look(Look::new().w_40()).child(
                                    MobileNavLinks::new(&LINKS)
                                        .active_label(active_label())
                                        .on_navigate(navigate)
                                        .shows_icons(true),
                                ),
                            )
                            .child(
                                NavLinks::new(&LINKS)
                                    .look(Look::new().max_md(|look| look.hidden()))
                                    .active_label(active_label())
                                    .on_navigate(navigate)
                                    .display(NavLinkDisplay::IconLabel),
                            ),
                    )
                    .child(LogoLink::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .justify_end()
                                    .gap_4(),
                            )
                            .child(UserMenu::new())
                            .child(
                                Button::new()
                                    .look(Look::new().sm(|look| look.aspect_square().px_0()))
                                    .child(SparklesIcon::new().look(Look::new().opacity(0.6)))
                                    .child(
                                        div()
                                            .look(Look::new().sm(|look| look.sr_only()))
                                            .child("Upgrade"),
                                    ),
                            ),
                    ),
            )
    }
}
