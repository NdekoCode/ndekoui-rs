use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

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

fn expanded_of(is_open: bool) -> &'static str {
    if is_open {
        return "true";
    }
    "false"
}

fn pill_of(
    tool: &'static Tool,
    connected: Signal<Vec<ToolId>>,
    open_id: Signal<Option<ToolId>>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<ToolId>,
) -> impl IntoView + use<> {
    let id = tool.id;
    let is_connected = Signal::derive(move || connected.with(|current| current.contains(&id)));
    let expanded = move || {
        let is_open = open_id.get() == Some(id);
        expanded_of(is_open)
    };
    let class = move || {
        let is_pressed = pressed.get() == Some(tool.press);
        cn(&[
            PILL,
            tone_of(is_connected.get()),
            pressed_quiet_of(is_pressed),
            FOCUS_RING,
        ])
    };
    let pick = move |_: ev::MouseEvent| on_pick.run(id);
    let name = name_of(tool);
    view! {
        <li>
            <button
                type="button"
                data-tool=tool.slug
                aria-expanded=expanded
                on:click=pick
                class=class
            >
                <BrandTile brand=id size=BrandTileSize::Sm />
                {name}
                <Show when=move || is_connected.get()>
                    <CheckIcon class="size-3" />
                </Show>
                <Show when=move || is_connected.get()>
                    <span class="sr-only">", connected"</span>
                </Show>
            </button>
        </li>
    }
}

/// A pill per tool that opens it, green with a check once connected.
#[component]
pub fn ToolPills(
    #[prop(into)] connected: Signal<Vec<ToolId>>,
    #[prop(into)] open_id: Signal<Option<ToolId>>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<ToolId>,
) -> impl IntoView {
    let pills = TOOLS
        .iter()
        .map(|tool| pill_of(tool, connected, open_id, pressed, on_pick));
    let pills = pills.collect_view();
    view! {
        <ul aria-label="Tools to connect" class="flex max-w-3xl flex-wrap justify-center gap-1.5">
            {pills}
        </ul>
    }
}
