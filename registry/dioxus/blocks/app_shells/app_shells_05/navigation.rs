use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, PinIcon, PinOffIcon, StoreIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarVariant,
};

use super::data::{Page, SHOP};
use super::glyphs::icon_of;
use super::model::{Shell, children_of, page_of, root_pages};

const MARK: &str = "bg-primary text-primary-foreground flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

#[component]
fn PinnedItem(id: &'static str, shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let label = page_of(id).label;
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton { onclick: move |_| shell.write().open(id),
                PinIcon {}
                span { class: "min-w-0 flex-1 truncate", "{label}" }
            }
            SidebarMenuAction {
                label: "Unpin {label}",
                shows_on_hover: true,
                onclick: move |_| shell.write().toggle_pin(id),
                PinOffIcon {}
            }
        }
    }
}

#[component]
fn RootItem(page: &'static Page, shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let current = shell.read().page().id;
    let is_inside = shell.read().is_inside(page.id);
    let children = children_of(page.id);
    let is_unfolded = is_inside && !children.is_empty();
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active: current == page.id,
                onclick: move |_| shell.write().open(page.id),
                {icon_of(page.id)(IconProps::default())}
                span { class: "min-w-0 flex-1 truncate", "{page.label}" }
            }
            if is_unfolded {
                SidebarMenuSub {
                    for child in children {
                        SidebarMenuSubItem { key: "{child.id}",
                            SidebarMenuSubButton {
                                is_active: shell.read().is_inside(child.id),
                                onclick: move |_| shell.write().open(child.id),
                                span { class: "min-w-0 flex-1 truncate", "{child.label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Navigation(shell: Signal<Shell>) -> Element {
    let pinned = shell.read().pinned.clone();
    let has_pinned = !pinned.is_empty();
    rsx! {
        Sidebar { variant: SidebarVariant::Inset, label: "Pages",
            SidebarHeader {
                div { class: "flex h-9 items-center gap-2 px-1",
                    span { "aria-hidden": "true", class: MARK, StoreIcon {} }
                    span { class: "min-w-0 truncate text-sm font-semibold", "{SHOP}" }
                }
            }
            SidebarContent {
                if has_pinned {
                    SidebarGroup {
                        SidebarGroupLabel { "Pinned" }
                        SidebarMenu {
                            for id in pinned {
                                PinnedItem { key: "{id}", id, shell }
                            }
                        }
                    }
                }
                SidebarGroup {
                    SidebarGroupLabel { "Kitchen" }
                    SidebarMenu {
                        for page in root_pages() {
                            RootItem { key: "{page.id}", page, shell }
                        }
                    }
                }
            }
            SidebarFooter {
                div { class: "flex items-center gap-2 px-1 py-1",
                    Avatar { seed: "Ade Bauer", class: "size-7" }
                    span { class: "min-w-0 truncate text-[13px] font-medium", "Ade Bauer" }
                }
            }
        }
    }
}
