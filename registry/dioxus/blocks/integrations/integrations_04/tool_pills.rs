use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{TOOLS, Tool, ToolId, name_of};

const PILL: &str = "flex h-7 cursor-pointer items-center gap-1.5 rounded-full ps-1.5 pe-2.5 text-xs transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97]";

const CONNECTED_PILL: &str = "bg-success/10 text-success-foreground";

const WAITING_PILL: &str = "bg-foreground/[0.05] text-foreground hover:bg-foreground/[0.08]";

fn tone_of(is_connected: bool) -> &'static str {
    if is_connected {
        return CONNECTED_PILL;
    }
    WAITING_PILL
}

#[component]
fn ToolPill(
    tool: &'static Tool,
    is_connected: bool,
    is_open: bool,
    is_pressed: bool,
    on_pick: EventHandler<ToolId>,
) -> Element {
    let id = tool.id;
    let name = name_of(tool);
    let class = cn(&[
        PILL,
        tone_of(is_connected),
        pressed_quiet_of(is_pressed),
        FOCUS_RING,
    ]);
    rsx! {
        li {
            button {
                r#type: "button",
                "data-tool": tool.slug,
                aria_expanded: "{is_open}",
                onclick: move |_| on_pick.call(id),
                class: "{class}",
                BrandTile { brand: id, size: BrandTileSize::Sm }
                "{name}"
                if is_connected {
                    CheckIcon { class: "size-3" }
                }
                if is_connected {
                    span { class: "sr-only", ", connected" }
                }
            }
        }
    }
}

/// A pill per tool that opens it, green with a check once connected.
#[component]
pub fn ToolPills(
    connected: Vec<ToolId>,
    open_id: Option<ToolId>,
    pressed: Option<&'static str>,
    on_pick: EventHandler<ToolId>,
) -> Element {
    rsx! {
        ul {
            aria_label: "Tools to connect",
            class: "flex max-w-3xl flex-wrap justify-center gap-1.5",
            for tool in TOOLS.iter() {
                ToolPill {
                    key: "{tool.slug}",
                    tool,
                    is_connected: connected.contains(&tool.id),
                    is_open: open_id == Some(tool.id),
                    is_pressed: pressed == Some(tool.press),
                    on_pick,
                }
            }
        }
    }
}
