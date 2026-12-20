use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, IconProps, SearchIcon};
use ndekoui_dioxus::position::Side;

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{NavGroup, PageId};

const SEARCH_FIELD: &str = "text-muted-foreground flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left";

const SEARCH_ICON_BUTTON: &str =
    "text-muted-foreground flex size-8 shrink-0 cursor-pointer items-center justify-center px-0";

fn heading_of(group: &NavGroup) -> &'static str {
    if let Some(team) = group.team {
        return team.name;
    }
    if let Some(label) = group.label {
        return label;
    }
    "Personal"
}

/// The search field of the sidebar; it opens the command palette. On the rail it is an icon
/// that names itself and its shortcut in a tooltip.
#[component]
pub fn SearchTrigger(is_collapsed: bool, on_open: EventHandler<()>) -> Element {
    if is_collapsed {
        let classes = cn(&[CONTROL_RECIPE, SEARCH_ICON_BUTTON]);
        return rsx! {
            Tooltip {
                TooltipTrigger {
                    plain: true,
                    aria_label: "Search",
                    onclick: move |_| on_open.call(()),
                    class: classes,
                    SearchIcon { class: "size-4" }
                }
                TooltipContent { side: Side::Right, class: "flex items-center gap-2",
                    "Search"
                    Kbd { "⌘K" }
                }
            }
        };
    }
    let classes = cn(&[CONTROL_RECIPE, SEARCH_FIELD]);
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_open.call(()),
            class: classes,
            SearchIcon { class: "size-4 shrink-0" }
            span { class: "min-w-0 flex-1 truncate", "Search" }
            Kbd { "⌘K" }
        }
    }
}

/// The command palette: a new task, then every page of the sidebar under its group.
#[component]
pub fn CommandPalette(
    open: bool,
    on_open_change: EventHandler<bool>,
    groups: &'static [NavGroup],
    on_navigate: EventHandler<PageId>,
    on_create_task: EventHandler<()>,
) -> Element {
    let create_task = move |_: String| {
        on_open_change.call(false);
        on_create_task.call(());
    };
    rsx! {
        CommandDialog {
            open,
            on_open_change,
            title: "Search",
            description: "Go to a page or run an action",
            CommandInput { placeholder: "Go to a page or run an action" }
            CommandList {
                CommandEmpty { "Nothing matches. Try the name of a page." }
                CommandGroup { heading: "Actions",
                    CommandItem { on_select: create_task,
                        CircleCheckIcon {}
                        "New task"
                        CommandShortcut { "C" }
                    }
                }
                for group in groups.iter() {
                    CommandGroup { key: "{group.id}", heading: heading_of(group),
                        for item in group.items.iter() {
                            CommandItem {
                                key: "{item.label}",
                                value: "{group.id} {item.label}",
                                on_select: move |_: String| {
                                    on_open_change.call(false);
                                    on_navigate.call(item.id);
                                },
                                {(item.icon)(IconProps::default())}
                                "{item.label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
