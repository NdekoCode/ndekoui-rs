use ndekoui_gpui::icons::{CompassIcon, FeatherIcon, HouseIcon, PlusIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
use super::parts::team_switcher::TeamSwitcher;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

const TEAMS: [&str; 3] = ["Acme Inc.", "Lumen Labs", "Junon"];

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: Some(HouseIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Explore",
        icon: Some(CompassIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Write",
        icon: Some(FeatherIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Search",
        icon: Some(SearchIcon),
    },
];

pub struct Navbar14 {
    key: Key,
}

component!(Navbar14);
ndekoui_gpui::default_new!(Navbar14);

#[allow(dead_code)]
impl Navbar14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar14 {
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
                            .gap_2()
                            .sm(|look| look.gap_4()),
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
                            .child(TeamSwitcher::new(&TEAMS).default_team(TEAMS[0])),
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
                                    .gap_2()
                                    .sm(|look| look.gap_4()),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().max_sm(|look| look.aspect_square().px_0()))
                                    .child(PlusIcon::new().look(Look::new().opacity(0.6)))
                                    .child(
                                        div()
                                            .look(Look::new().max_sm(|look| look.sr_only()))
                                            .child("Post"),
                                    ),
                            )
                            .child(NotificationMenu::new())
                            .child(UserMenu::new()),
                    ),
            )
    }
}
