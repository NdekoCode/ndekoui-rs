use dioxus::prelude::*;

use super::content::{NavGroup, NavItem, docs_path_of, motion_groups, shown_items_of};
use crate::site::tray::{Tray, TrayCell};

const LINK: &str = "text-muted-foreground hover:text-foreground bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex h-7 items-center rounded-full px-3 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

fn link_view(item: &'static NavItem) -> Element {
    let href = docs_path_of(item.slug);
    rsx! {
        li {
            a { href, class: LINK, "{item.name}" }
        }
    }
}

fn family_view(family: &'static NavGroup) -> Element {
    let items = shown_items_of(family);
    let count = items.len();
    let links = items.into_iter().map(link_view);
    rsx! {
        TrayCell { class: "flex flex-col gap-3 p-5",
            p { class: "flex items-baseline justify-between gap-3 text-base font-medium",
                "{family.name}"
                span { class: "text-muted-foreground text-[13px] font-normal tabular-nums",
                    "{count}"
                }
            }
            ul { class: "-mx-1 flex flex-wrap gap-1", {links} }
        }
    }
}

#[component]
pub fn MotionIndex() -> Element {
    let families = motion_groups().into_iter().map(family_view);
    rsx! {
        Tray { class: "not-prose", {families} }
    }
}
