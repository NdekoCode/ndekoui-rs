use ndekoui_gpui::icons::Icon;
use ndekoui_gpui::prelude::*;

use super::mega_inks::Ink;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone, Copy)]
pub struct MenuLink {
    pub label: &'static str,
    pub href: &'static str,
    pub line: Option<&'static str>,
    pub icon: Option<Icon>,
}

#[derive(Clone, Copy)]
pub struct MenuPhoto {
    pub src: &'static str,
    pub position: Option<&'static str>,
}

#[derive(Clone, Copy)]
pub struct MenuCard {
    pub label: &'static str,
    pub href: &'static str,
    pub line: &'static str,
    pub picture: fn() -> AnyElement,
    pub ink: Ink,
    pub photo: Option<MenuPhoto>,
}

#[derive(Clone, Copy)]
pub struct MenuColumn {
    pub card: Option<MenuCard>,
    pub links: &'static [MenuLink],
    pub more: Option<NavLink>,
}

#[derive(Clone, Copy)]
pub struct MegaMenuEntry {
    pub label: &'static str,
    pub columns: &'static [MenuColumn],
}

impl PartialEq for MenuColumn {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl PartialEq for MegaMenuEntry {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeaderActions {
    pub secondary: NavLink,
    pub primary: NavLink,
    pub scrolled: NavLink,
}

fn links_of_column(column: &MenuColumn) -> Vec<NavLink> {
    let mut links = Vec::new();
    if let Some(card) = column.card {
        links.push(NavLink {
            label: card.label,
            href: card.href,
        });
    }
    for link in column.links {
        links.push(NavLink {
            label: link.label,
            href: link.href,
        });
    }
    links
}

pub fn pages_of(menu: &MegaMenuEntry) -> Vec<NavLink> {
    let columns = menu.columns.iter();
    columns.flat_map(links_of_column).collect()
}
