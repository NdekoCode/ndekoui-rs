use ndekoui_gpui::prelude::*;

use crate::components::ui::kbd::Kbd;

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
use super::parts::search_field::SearchField;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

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

pub struct Navbar08 {
    key: Key,
}

component!(Navbar08);
ndekoui_gpui::default_new!(Navbar08);

#[allow(dead_code)]
impl Navbar08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar08 {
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
                                MobileNav::new().look(Look::new().w(rems(9.0))).child(
                                    MobileNavLinks::new(&LINKS)
                                        .active_label(active_label())
                                        .on_navigate(navigate),
                                ),
                            )
                            .child(LogoLink::new()),
                    )
                    .child(
                        div().look(Look::new().flex_grow_1()).child(
                            SearchField::new()
                                .container_look(Look::new().mx_auto().w_full().max_w_80())
                                .end(Kbd::new().child("⌘K").into_any_element()),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .justify_end()
                                    .gap_2(),
                            )
                            .child(NotificationMenu::new())
                            .child(UserMenu::new()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().pb_3().max_md(|look| look.hidden()))
                    .child(
                        NavLinks::new(&LINKS)
                            .look(Look::new().ml_neg_3())
                            .active_label(active_label())
                            .on_navigate(navigate),
                    ),
            )
    }
}
