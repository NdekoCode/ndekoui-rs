use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, IconProps, SearchIcon};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::Kbd;

use super::data::{NavGroup, PageId};

const SEARCH_TRIGGER: &str = "text-muted-foreground flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left";

/// The heading of a group: the team's current name, the group's label, or Personal.
fn heading_of(group: &NavGroup, team_name: &str) -> String {
    if group.team.is_some() {
        return team_name.to_string();
    }
    if let Some(label) = group.label {
        return label.to_string();
    }
    "Personal".to_string()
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

/// The command palette: a new task, then every page of the sidebar under its group.
#[component]
pub fn CommandPalette(
    open: bool,
    on_open_change: EventHandler<bool>,
    groups: &'static [NavGroup],
    team_name: String,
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
                    CommandGroup {
                        key: "{group.id}",
                        heading: heading_of(group, &team_name),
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
