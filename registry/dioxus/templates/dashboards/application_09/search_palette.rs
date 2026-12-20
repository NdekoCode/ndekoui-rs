use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{IconProps, SearchIcon, ShieldCheckIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_ORDER, NavGroup, PageId, agent_of};

const SEARCH_FIELD: &str = "text-muted-foreground hidden h-8 w-56 cursor-pointer items-center gap-2 px-2.5 text-start @2xl/app:flex";

fn heading_of(group: &NavGroup) -> &'static str {
    let Some(label) = group.label else {
        return "Pages";
    };
    label
}

/// The search of the top bar: an icon on narrow screens, a field with its
/// shortcut on wide ones. Both open the palette.
#[component]
pub fn SearchTrigger(on_open: EventHandler<()>) -> Element {
    let field_class = cn(&[CONTROL_RECIPE, SEARCH_FIELD]);
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: "Search",
            onclick: move |_| on_open.call(()),
            class: "text-muted-foreground @2xl/app:hidden",
            SearchIcon {}
        }
        button {
            r#type: "button",
            onclick: move |_| on_open.call(()),
            class: field_class,
            SearchIcon { class: "size-4 shrink-0" }
            span { class: "min-w-0 flex-1 truncate", "Search" }
            Kbd { "⌘K" }
        }
    }
}

/// The palette: review the requests while some wait, go to a page, or
/// find an agent.
#[component]
pub fn SearchPalette(
    open: bool,
    groups: &'static [NavGroup],
    can_review: bool,
    on_open_change: EventHandler<bool>,
    on_navigate: EventHandler<PageId>,
    on_review: EventHandler<()>,
) -> Element {
    let review = move |_: String| {
        on_open_change.call(false);
        on_review.call(());
    };
    let go_to_agents = move |_: String| {
        on_open_change.call(false);
        on_navigate.call(PageId::Agents);
    };
    let agents = AGENT_ORDER.map(agent_of);
    rsx! {
        CommandDialog {
            open,
            on_open_change,
            title: "Search",
            description: "Go to a page, an agent or a request",
            CommandInput { placeholder: "Go to a page, an agent or a request" }
            CommandList {
                CommandEmpty { "Nothing matches. Try the name of an agent." }
                if can_review {
                    CommandGroup { heading: "Actions",
                        CommandItem { on_select: review,
                            ShieldCheckIcon {}
                            "Review requests"
                        }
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
                CommandGroup { heading: "Agents",
                    for agent in agents {
                        CommandItem {
                            key: "{agent.name}",
                            value: "agent {agent.name}",
                            on_select: go_to_agents,
                            MeshTile {
                                seed: agent.name,
                                color: series_color_of(agent.series),
                                size: MeshTileSize::Sm,
                            }
                            "{agent.name}"
                        }
                    }
                }
            }
        }
    }
}
