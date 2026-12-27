use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, CreditCardIcon, LogOutIcon, PlusIcon, UserIcon};
use ndekoui_dioxus::position::{Align, Side};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::sidebar_04::parts::demo::{DemoFrame, PageButton, PageView, PersonFace};
use crate::components::sidebar_04::parts::pages::{page_of, pages_of};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButtonSize, SidebarProvider,
    sidebar_menu_button_variants, use_sidebar,
};

struct Workspace {
    name: &'static str,
    plan: &'static str,
    page_ids: [&'static str; 4],
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        plan: "Business plan",
        page_ids: ["inbox", "tasks", "customers", "reports"],
    },
    Workspace {
        name: "Harbor Freight Co",
        plan: "Team plan",
        page_ids: ["orders", "invoices", "customers", "files"],
    },
    Workspace {
        name: "Side projects",
        plan: "Free plan",
        page_ids: ["tasks", "calendar", "files", "inbox"],
    },
];

const TWO_LINES: &str = "flex min-w-0 flex-1 flex-col";

const LINE: &str = "truncate text-[13px] font-medium";

const HINT: &str = "text-muted-foreground truncate text-xs font-normal";

const TILE: &str = "size-6 rounded-md";

fn workspace_of(name: &str) -> &'static Workspace {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    found.unwrap_or(&WORKSPACES[0])
}

fn menu_side_of(is_narrow: bool) -> Side {
    if is_narrow {
        return Side::Top;
    }
    Side::Right
}

#[component]
fn WorkspaceMenu(chosen: Signal<String>, on_choose: EventHandler<String>) -> Element {
    let workspace = workspace_of(&chosen());
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                MeshTile { seed: workspace.name, class: TILE }
                span { class: TWO_LINES,
                    span { class: LINE, "{workspace.name}" }
                    span { class: HINT, "{workspace.plan}" }
                }
                ChevronsUpDownIcon { class: "size-3.5" }
            }
            DropdownMenuContent { class: "w-60",
                DropdownMenuLabel { "Workspaces" }
                DropdownMenuRadioGroup { value: chosen(), on_value_change: move |name: String| on_choose.call(name),
                    for option in WORKSPACES.iter() {
                        DropdownMenuRadioItem { key: "{option.name}", value: option.name, close_on_click: true,
                            MeshTile { seed: option.name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                            span { class: "min-w-0 flex-1 truncate", "{option.name}" }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    onclick: move |_| {
                        toast::message("The new workspace form would open here", ToastOptions::new());
                    },
                    PlusIcon {}
                    "New workspace"
                }
            }
        }
    }
}

#[component]
fn UserMenuButton() -> Element {
    let sidebar = use_sidebar();
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                PersonFace { name: "Naomi Adler", hint: "naomi@halden.example" }
                ChevronsUpDownIcon { class: "size-3.5" }
            }
            DropdownMenuContent {
                side: menu_side_of(sidebar.is_narrow()),
                align: Align::End,
                class: "w-52",
                DropdownMenuItem {
                    onclick: move |_| {
                        toast::message("Your profile would open here", ToastOptions::new());
                    },
                    UserIcon {}
                    "Profile"
                }
                DropdownMenuItem {
                    onclick: move |_| {
                        toast::message("Billing would open here", ToastOptions::new());
                    },
                    CreditCardIcon {}
                    "Billing"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    onclick: move |_| {
                        toast::message("You would be signed out here", ToastOptions::new());
                    },
                    LogOutIcon {}
                    "Sign out"
                }
            }
        }
    }
}

#[component]
pub fn Sidebar04() -> Element {
    let mut chosen = use_signal(|| WORKSPACES[0].name.to_string());
    let mut active = use_signal(|| "tasks".to_string());
    let workspace = workspace_of(&chosen());
    let choose = move |name: String| {
        let first_page = workspace_of(&name).page_ids[0];
        active.set(first_page.to_string());
        chosen.set(name);
    };
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { collapsible: SidebarCollapsible::Icon, label: "Workspace navigation",
                    SidebarHeader {
                        WorkspaceMenu { chosen, on_choose: choose }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for page in pages_of(&workspace.page_ids) {
                                    PageButton { key: "{workspace.name}-{page.id}", page, active }
                                }
                            }
                        }
                    }
                    SidebarFooter {
                        UserMenuButton {}
                    }
                }
                SidebarInset {
                    PageView { page: page_of(&active()),
                        span { class: "text-muted-foreground truncate text-xs", "{workspace.name}" }
                    }
                }
            }
            LiveRegion { message: workspace.name }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
