use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{TOOLS, Tool, ToolId};

/// The grey layer takes presses; the colour layer is the same rows, drawn
/// through the window.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DriftLayer {
    Grey,
    Colour,
}

struct RowSpec {
    seconds: u32,
    is_reversed: bool,
    offset: usize,
}

const ROWS: [RowSpec; 3] = [
    RowSpec {
        seconds: 46,
        is_reversed: false,
        offset: 0,
    },
    RowSpec {
        seconds: 58,
        is_reversed: true,
        offset: 4,
    },
    RowSpec {
        seconds: 38,
        is_reversed: false,
        offset: 8,
    },
];

/// Half of the copies is what one loop travels, so two copies must be wider
/// than the stage.
const COPIES: usize = 4;

const TRACK: &str = "flex w-max motion-safe:animate-marquee group-data-[held=true]/reel:[animation-play-state:paused]!";

const GREY_TILE: &str = "block cursor-pointer rounded-[10px] transition-[filter,opacity] duration-300 ease-(--ease-out-strong) outline-none hover:opacity-100";

fn rotated_tools(offset: usize) -> Vec<&'static Tool> {
    let head = &TOOLS[offset..];
    let tail = &TOOLS[..offset];
    let mut tools: Vec<&'static Tool> = head.iter().collect();
    tools.extend(tail.iter());
    tools
}

fn direction_of(is_reversed: bool) -> &'static str {
    if is_reversed {
        return "[animation-direction:reverse]!";
    }
    ""
}

fn quiet_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "";
    }
    "opacity-70 grayscale"
}

#[component]
fn GreyTile(tool: &'static Tool, is_connected: bool, on_pick: EventHandler<ToolId>) -> Element {
    let class = cn(&[GREY_TILE, quiet_of(is_connected)]);
    let id = tool.id;
    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            onclick: move |_| on_pick.call(id),
            class: "{class}",
            BrandTile { brand: id, size: BrandTileSize::Xxl }
        }
    }
}

#[component]
fn Tile(
    tool: &'static Tool,
    layer: DriftLayer,
    connected: Vec<ToolId>,
    on_pick: Option<EventHandler<ToolId>>,
) -> Element {
    let is_grey = layer == DriftLayer::Grey;
    let Some(pick) = on_pick else {
        return rsx! {
            BrandTile { brand: tool.id, size: BrandTileSize::Xxl }
        };
    };
    if !is_grey {
        return rsx! {
            BrandTile { brand: tool.id, size: BrandTileSize::Xxl }
        };
    }
    let is_connected = connected.contains(&tool.id);
    rsx! {
        GreyTile { tool, is_connected, on_pick: pick }
    }
}

#[component]
fn DriftRow(
    offset: usize,
    seconds: u32,
    is_reversed: bool,
    layer: DriftLayer,
    connected: Vec<ToolId>,
    on_pick: Option<EventHandler<ToolId>>,
) -> Element {
    let tools = rotated_tools(offset);
    let style = format!("--marquee-duration:{seconds}s");
    let class = cn(&[TRACK, direction_of(is_reversed)]);
    rsx! {
        div { class: "flex overflow-hidden",
            div { style: "{style}", class: "{class}",
                for copy in 0..COPIES {
                    ul { key: "{copy}", class: "flex shrink-0 gap-3 pe-3",
                        for tool in tools.iter().copied() {
                            li { key: "{tool.slug}",
                                Tile {
                                    tool,
                                    layer,
                                    connected: connected.clone(),
                                    on_pick,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The grey layer and the colour layer are the same rows on the same clock,
/// so they stay in step.
#[component]
pub fn DriftRows(
    layer: DriftLayer,
    connected: Vec<ToolId>,
    on_pick: Option<EventHandler<ToolId>>,
) -> Element {
    rsx! {
        div { class: "absolute inset-x-0 top-8 flex flex-col gap-3",
            for row in ROWS.iter() {
                DriftRow {
                    key: "{row.offset}",
                    offset: row.offset,
                    seconds: row.seconds,
                    is_reversed: row.is_reversed,
                    layer,
                    connected: connected.clone(),
                    on_pick,
                }
            }
        }
    }
}
