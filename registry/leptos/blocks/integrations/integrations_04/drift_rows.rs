use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
fn GreyTile(
    tool: &'static Tool,
    is_connected: Signal<bool>,
    on_pick: Callback<ToolId>,
) -> impl IntoView {
    let class = move || cn(&[GREY_TILE, quiet_of(is_connected.get())]);
    let pick = move |_: ev::MouseEvent| on_pick.run(tool.id);
    view! {
        <button type="button" tabindex="-1" on:click=pick class=class>
            <BrandTile brand=tool.id size=BrandTileSize::Xxl />
        </button>
    }
}

fn tile_of(
    tool: &'static Tool,
    layer: DriftLayer,
    connected: Signal<Vec<ToolId>>,
    on_pick: Option<Callback<ToolId>>,
) -> AnyView {
    let is_grey = layer == DriftLayer::Grey;
    let Some(pick) = on_pick else {
        return view! { <BrandTile brand=tool.id size=BrandTileSize::Xxl /> }.into_any();
    };
    if !is_grey {
        return view! { <BrandTile brand=tool.id size=BrandTileSize::Xxl /> }.into_any();
    }
    let id = tool.id;
    let is_connected = Signal::derive(move || connected.with(|current| current.contains(&id)));
    view! { <GreyTile tool=tool is_connected=is_connected on_pick=pick /> }.into_any()
}

fn copy_of(
    tools: &[&'static Tool],
    layer: DriftLayer,
    connected: Signal<Vec<ToolId>>,
    on_pick: Option<Callback<ToolId>>,
) -> impl IntoView + use<> {
    let tiles = tools.iter().map(|tool| {
        let tile = tile_of(tool, layer, connected, on_pick);
        view! { <li>{tile}</li> }
    });
    let tiles = tiles.collect_view();
    view! { <ul class="flex shrink-0 gap-3 pe-3">{tiles}</ul> }
}

fn drift_row_of(
    row: &RowSpec,
    layer: DriftLayer,
    connected: Signal<Vec<ToolId>>,
    on_pick: Option<Callback<ToolId>>,
) -> impl IntoView + use<> {
    let tools = rotated_tools(row.offset);
    let style = format!("--marquee-duration:{}s", row.seconds);
    let class = cn(&[TRACK, direction_of(row.is_reversed)]);
    let copies = (0..COPIES).map(|_| copy_of(&tools, layer, connected, on_pick));
    let copies = copies.collect_view();
    view! {
        <div class="flex overflow-hidden">
            <div style=style class=class>
                {copies}
            </div>
        </div>
    }
}

/// The grey layer and the colour layer are the same rows on the same clock,
/// so they stay in step.
#[component]
pub fn DriftRows(
    layer: DriftLayer,
    #[prop(into)] connected: Signal<Vec<ToolId>>,
    #[prop(optional)] on_pick: Option<Callback<ToolId>>,
) -> impl IntoView {
    let rows = ROWS
        .iter()
        .map(|row| drift_row_of(row, layer, connected, on_pick));
    let rows = rows.collect_view();
    view! { <div class="absolute inset-x-0 top-8 flex flex-col gap-3">{rows}</div> }
}
