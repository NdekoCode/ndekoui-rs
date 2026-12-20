use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon};

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Workspace;

const TRIGGER: &str = "flex h-9 min-w-0 flex-1 items-center gap-2 rounded-md px-1 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn member_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

/// The workspace at the top of the sidebar, opening a menu to switch to another one. On the
/// rail only its mark shows.
#[component]
pub fn WorkspaceSwitcher(
    workspaces: &'static [Workspace],
    current: &'static Workspace,
    is_collapsed: bool,
    on_select: EventHandler<&'static str>,
) -> Element {
    let select_workspace = move |value: String| {
        let found = workspaces.iter().find(|workspace| workspace.id == value);
        if let Some(workspace) = found {
            on_select.call(workspace.id);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: TRIGGER, aria_label: "Workspace: {current.name}",
                CompanyMark { seed: current.name, class: "size-6 rounded-md" }
                if !is_collapsed {
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-semibold",
                        "{current.name}"
                    }
                    ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                }
            }
            DropdownMenuContent { class: "w-64",
                DropdownMenuLabel { "Workspaces" }
                DropdownMenuRadioGroup { value: current.id, on_value_change: select_workspace,
                    for workspace in workspaces.iter() {
                        DropdownMenuRadioItem {
                            key: "{workspace.id}",
                            value: workspace.id,
                            close_on_click: true,
                            class: "h-9",
                            CompanyMark { seed: workspace.name }
                            span { class: "min-w-0 flex-1 truncate", "{workspace.name}" }
                            Kbd { "aria-hidden": "true", "{workspace.member_count}" }
                            span { class: "sr-only", {member_count_label_of(workspace.member_count)} }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    SettingsIcon {}
                    "Workspace settings"
                }
                DropdownMenuItem {
                    PlusIcon {}
                    "Add workspace"
                }
            }
        }
    }
}
