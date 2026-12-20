use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon};

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Workspace;

const TRIGGER: &str = "flex h-9 min-w-0 flex-1 items-center gap-2 rounded-md px-1.5 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn member_count_label_of(count: u32) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

/// The workspace at the top of the sidebar, opening its menu. The settings know one workspace,
/// so the list holds it alone and picking it keeps it.
#[component]
pub fn WorkspaceSwitcher(current: Workspace, on_open_settings: EventHandler<()>) -> Element {
    let member_count_label = member_count_label_of(current.member_count);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: TRIGGER, aria_label: "Workspace: {current.name}",
                CompanyMark { seed: current.id, class: "size-6 rounded-md" }
                span { class: "min-w-0 flex-1 truncate text-[13px] font-semibold", "{current.name}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { class: "w-64",
                DropdownMenuLabel { "Workspaces" }
                DropdownMenuRadioGroup { value: current.id,
                    DropdownMenuRadioItem {
                        value: current.id,
                        close_on_click: true,
                        class: "h-9",
                        CompanyMark { seed: current.id }
                        span { class: "min-w-0 flex-1 truncate", "{current.name}" }
                        Kbd { "aria-hidden": "true", "{current.member_count}" }
                        span { class: "sr-only", {member_count_label} }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { onclick: move |_| on_open_settings.call(()),
                    SettingsIcon {}
                    "Settings"
                }
                DropdownMenuItem {
                    PlusIcon {}
                    "Add workspace"
                }
            }
        }
    }
}
