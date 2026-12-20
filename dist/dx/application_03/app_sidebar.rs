use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowLeftIcon;
use ndekoui_dioxus::motion::use_travel_group;

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{NAV_ROW, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

/// The name of a group of pages, when it has one.
#[component]
fn GroupLabel(group: &'static NavGroup) -> Element {
    let Some(label) = group.label else {
        return rsx! {};
    };
    rsx! {
        p { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
            "{label}"
        }
    }
}

/// The settings rail. Back to app is a plain link, so the template can point it at the app it
/// lives in.
#[component]
pub fn AppSidebar(
    workspace: Workspace,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    person: &'static Person,
    name: String,
    role: String,
    photo: String,
    on_navigate: EventHandler<PageId>,
    on_open_search: EventHandler<()>,
) -> Element {
    let indicator = use_travel_group();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                WorkspaceSwitcher {
                    current: workspace,
                    on_open_settings: move |_| on_navigate.call(PageId::Workspace),
                }
                div { class: "flex items-center",
                    SearchTrigger { on_open: on_open_search }
                }
            }
            nav {
                aria_label: "Settings",
                class: "-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-2",
                a { href: "#", class: NAV_ROW,
                    ArrowLeftIcon {}
                    span { class: "relative min-w-0 flex-1 truncate", "Back to app" }
                }
                for group in groups.iter() {
                    div { key: "{group.id}", class: "flex flex-col gap-0.5",
                        GroupLabel { group }
                        ul { class: "flex flex-col gap-px",
                            for item in group.items.iter() {
                                NavRow {
                                    key: "{item.label}",
                                    item,
                                    is_active: item.id == active_page_id,
                                    indicator,
                                    on_select: on_navigate,
                                }
                            }
                        }
                    }
                }
            }
            AccountMenu {
                person,
                name,
                role,
                photo,
                on_open_settings: on_navigate,
            }
        }
    }
}
