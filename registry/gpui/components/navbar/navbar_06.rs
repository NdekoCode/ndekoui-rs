use ndekoui_gpui::icons::{FileTextIcon, GlobeIcon, HomeIcon, LayersIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use super::parts::ghost_select::{GhostSelect, GhostSelectOption};
use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::theme_toggle::ThemeToggle;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: Some(HomeIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Projects",
        icon: Some(LayersIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Documentation",
        icon: Some(FileTextIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Team",
        icon: Some(UsersIcon),
    },
];

const LANGUAGES: [GhostSelectOption; 5] = [
    GhostSelectOption {
        value: "en",
        label: "En",
    },
    GhostSelectOption {
        value: "es",
        label: "Es",
    },
    GhostSelectOption {
        value: "fr",
        label: "Fr",
    },
    GhostSelectOption {
        value: "de",
        label: "De",
    },
    GhostSelectOption {
        value: "ja",
        label: "Ja",
    },
];

pub struct Navbar06 {
    key: Key,
}

component!(Navbar06);
ndekoui_gpui::default_new!(Navbar06);

#[allow(dead_code)]
impl Navbar06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (active_label, navigate) = use_active_link(window, cx, "Dashboard");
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
                                    .child(
                                        NavLinks::new(&LINKS)
                                            .look(Look::new().max_md(|look| look.hidden()))
                                            .active_label(active_label())
                                            .on_navigate(navigate)
                                            .display(NavLinkDisplay::Icon),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(ThemeToggle::new())
                            .child(
                                GhostSelect::new(&LANGUAGES)
                                    .default_value("en")
                                    .label("Select language")
                                    .icon(
                                        GlobeIcon::new()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .into_any_element(),
                                    )
                                    .value_look(Look::new().max_sm(|look| look.hidden())),
                            )
                            .child(UserMenu::new()),
                    ),
            )
    }
}
