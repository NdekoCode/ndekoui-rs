use ndekoui_gpui::icons::{HashIcon, HouseIcon, MailIcon, UsersRoundIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::expandable_search::ExpandableSearch;
use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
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
        label: "Channels",
        icon: Some(HashIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Groups",
        icon: Some(UsersRoundIcon),
    },
];

pub struct Navbar09 {
    key: Key,
}

component!(Navbar09);
ndekoui_gpui::default_new!(Navbar09);

#[allow(dead_code)]
impl Navbar09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (active_label, navigate) = use_active_link(window, cx, "");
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
                                MobileNav::new().look(Look::new().w_48()).child(
                                    MobileNavLinks::new(&LINKS)
                                        .active_label(active_label())
                                        .on_navigate(navigate)
                                        .shows_icons(true),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_6())
                                    .child(LogoLink::new())
                                    .child(ExpandableSearch::new()),
                            ),
                    )
                    .child(
                        NavLinks::new(&LINKS)
                            .look(Look::new().max_md(|look| look.hidden()))
                            .active_label(active_label())
                            .on_navigate(navigate)
                            .display(NavLinkDisplay::Icon),
                    )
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
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(
                                        Button::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Icon)
                                            .aria_label("Open messages, new messages")
                                            .child(MailIcon::new())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().primary)
                                                            .absolute()
                                                            .top_1p5()
                                                            .right_1p5()
                                                            .size_1p5()
                                                            .rounded_full(),
                                                    )
                                                    .data("aria-hidden", true),
                                            ),
                                    )
                                    .child(NotificationMenu::new()),
                            )
                            .child(UserMenu::new()),
                    ),
            )
    }
}
