use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{CubicBezier, Transition, TravelGroup, use_travel};

use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{DIRECTIONS, Direction, DirectionId};
use super::direction_art::DirectionArt;

pub const ART_STYLE: &str = "border-radius:10px";

/// motion's own transition for a `layoutId` that sets none.
pub const ART_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const TILE: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-2 rounded-xl p-2 text-start transition-[background-color,opacity,scale] duration-200 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn tone_of(is_picked: bool, is_stepped_back: bool) -> &'static str {
    if is_picked {
        return "bg-foreground/[0.08]";
    }
    if is_stepped_back {
        return "bg-foreground/[0.03] opacity-60 scale-[0.97] hover:opacity-100";
    }
    "bg-foreground/[0.04] hover:bg-foreground/[0.07]"
}

/// React writes a boolean ARIA state as its text.
fn flag_of(is_on: bool) -> &'static str {
    if is_on {
        return "true";
    }
    "false"
}

/// The art of a tile, which travels to the brief when the tile is picked
/// and back when another one is, as motion's `layoutId`.
#[component]
fn TileArt(direction: &'static Direction, group: TravelGroup) -> Element {
    let part = group.part(direction.id.key());
    let travel = use_travel(part, ART_TRAVEL);
    rsx! {
        span {
            style: ART_STYLE,
            class: "block overflow-hidden",
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            DirectionArt { direction }
        }
    }
}

#[component]
fn DirectionTile(
    direction: &'static Direction,
    is_picked: bool,
    is_stepped_back: bool,
    is_pressed: bool,
    group: TravelGroup,
    on_pick: EventHandler<DirectionId>,
) -> Element {
    let id = direction.id;
    let tone = tone_of(is_picked, is_stepped_back);
    let press = pressed_quiet_of(is_pressed);
    let classes = cn(&[TILE, tone, press]);
    rsx! {
        button {
            r#type: "button",
            "data-direction-tile": id.key(),
            "aria-pressed": flag_of(is_picked),
            onclick: move |_| on_pick.call(id),
            class: classes,
            span { class: "block overflow-hidden rounded-[10px]",
                if !is_picked {
                    TileArt { direction, group }
                }
                if is_picked {
                    span { class: "bg-foreground/[0.06] block aspect-[4/3] w-full" }
                }
            }
            span { class: "px-1 text-[13px] font-medium", "{direction.name}" }
        }
    }
}

/// The four directions to start from. The picked one leaves an empty frame
/// behind, and the others step back.
#[component]
pub fn DirectionTiles(
    #[props(!optional)] picked_id: Option<DirectionId>,
    #[props(!optional)] pressed: Option<&'static str>,
    group: TravelGroup,
    on_pick: EventHandler<DirectionId>,
) -> Element {
    let has_picked = picked_id.is_some();
    rsx! {
        ul { aria_label: "Visual directions", class: "grid grid-cols-2 gap-3",
            for direction in DIRECTIONS.iter() {
                li { key: "{direction.name}",
                    DirectionTile {
                        direction,
                        is_picked: picked_id == Some(direction.id),
                        is_stepped_back: has_picked && picked_id != Some(direction.id),
                        is_pressed: pressed == Some(direction.id.press()),
                        group,
                        on_pick,
                    }
                }
            }
        }
    }
}
