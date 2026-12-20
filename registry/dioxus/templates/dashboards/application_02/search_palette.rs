use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{IconProps, SearchIcon};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::Kbd;

use super::data::{NavGroup, PageId};

const SEARCH_TRIGGER: &str = "text-muted-foreground flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left";

fn heading_of(group: &NavGroup) -> &'static str {
    if let Some(team) = group.team {
        return team.name;
    }
    if let Some(label) = group.label {
        return label;
    }
    "Personal"
}

/// The search field of the sidebar; it opens the command palette.
#[component]
pub fn SearchTrigger(on_open: EventHandler<()>) -> Element {
    let classes = cn(&[CONTROL_RECIPE, SEARCH_TRIGGER]);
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

/// The command palette: every report of the sidebar under its group.
#[component]
pub fn CommandPalette(
    open: bool,
    on_open_change: EventHandler<bool>,
    groups: &'static [NavGroup],
    on_navigate: EventHandler<PageId>,
) -> Element {
    rsx! {
        CommandDialog {
            open,
            on_open_change,
            title: "Search",
            description: "Go to a report",
            CommandInput { placeholder: "Go to a report" }
            CommandList {
                CommandEmpty { "Nothing matches. Try the name of a report." }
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
