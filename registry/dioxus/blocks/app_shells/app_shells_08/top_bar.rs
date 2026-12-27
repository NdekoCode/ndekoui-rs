use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::WORKSPACES;
use super::model::{PAGES, Shell};

const SWITCHER: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex h-9 min-w-0 cursor-pointer items-center gap-2 rounded-lg px-1.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const TAB: &str = "focus-visible:ring-ring/25 relative flex h-8 cursor-pointer items-center gap-1.5 rounded-full px-3 text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

pub fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
fn Switcher(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let workspace = shell.read().workspace();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: SWITCHER, aria_label: "Workspace: {workspace.name}",
                CompanyMark { seed: workspace.id, size: CompanyMarkSize::Sm }
                span { class: "min-w-0 truncate text-[13px] font-semibold", "{workspace.name}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { class: "w-64",
                DropdownMenuRadioGroup {
                    value: workspace.id,
                    on_value_change: move |id: String| shell.write().change_workspace(&id),
                    for choice in WORKSPACES.iter() {
                        DropdownMenuRadioItem {
                            key: "{choice.id}",
                            value: choice.id,
                            close_on_click: true,
                            class: "h-auto py-2",
                            CompanyMark { seed: choice.id, size: CompanyMarkSize::Sm }
                            span { class: "flex min-w-0 flex-col",
                                span { class: "truncate font-medium", "{choice.name}" }
                                span { class: "text-muted-foreground text-xs", "{choice.plan}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TopBar(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let current = shell.read().page;
    rsx! {
        header { class: "bg-card hairline-b border-border flex h-14 shrink-0 items-center gap-2 px-3",
            SidebarTrigger { label: "Toggle the projects", class: "hidden @3xl/sidebar:inline-flex" }
            Switcher { shell }
            nav { "aria-label": "Pages", class: "mx-auto hidden items-center gap-1 @3xl/sidebar:flex",
                for page in PAGES {
                    button {
                        key: "{page.label()}",
                        r#type: "button",
                        "aria-current": current_of(page == current),
                        onclick: move |_| shell.write().open(page),
                        class: cn(&[TAB, tab_look_of(page == current)]),
                        "{page.label()}"
                    }
                }
            }
            Avatar { seed: "June Adeyemi", class: "ml-auto size-8 @3xl/sidebar:ml-0" }
        }
    }
}
