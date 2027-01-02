use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbSeparator,
};

use super::parts::ghost_select::{GhostSelect, GhostSelectOption};
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkItem, NavLinks};
use super::parts::settings_menu::SettingsMenu;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Docs",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "API reference",
        icon: None,
    },
];

const ACCOUNT_TYPES: [GhostSelectOption; 3] = [
    GhostSelectOption {
        value: "personal",
        label: "Personal",
    },
    GhostSelectOption {
        value: "team",
        label: "Team",
    },
    GhostSelectOption {
        value: "business",
        label: "Business",
    },
];

const PROJECTS: [GhostSelectOption; 2] = [
    GhostSelectOption {
        value: "main",
        label: "Main project",
    },
    GhostSelectOption {
        value: "side",
        label: "Side project",
    },
];

pub struct Navbar13 {
    key: Key,
}

component!(Navbar13);
ndekoui_gpui::default_new!(Navbar13);

#[allow(dead_code)]
impl Navbar13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar13 {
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
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                MobileNav::new().look(Look::new().w_40()).child(
                                    MobileNavLinks::new(&LINKS)
                                        .active_label(active_label())
                                        .on_navigate(navigate),
                                ),
                            )
                            .child(
                                Breadcrumb::new().child(
                                    BreadcrumbList::new()
                                        .child(
                                            BreadcrumbItem::new().child(
                                                GhostSelect::new(&ACCOUNT_TYPES)
                                                    .look(Look::new().px_1p5())
                                                    .default_value("personal")
                                                    .label("Select account type"),
                                            ),
                                        )
                                        .child(BreadcrumbSeparator::new().child("/"))
                                        .child(
                                            BreadcrumbItem::new().child(
                                                GhostSelect::new(&PROJECTS)
                                                    .look(Look::new().px_1p5())
                                                    .default_value("main")
                                                    .label("Select project"),
                                            ),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        NavLinks::new(&LINKS)
                                            .look(Look::new().max_md(|look| look.hidden()))
                                            .active_label(active_label())
                                            .on_navigate(navigate),
                                    )
                                    .child(SettingsMenu::new()),
                            )
                            .child(UserMenu::new()),
                    ),
            )
    }
}
