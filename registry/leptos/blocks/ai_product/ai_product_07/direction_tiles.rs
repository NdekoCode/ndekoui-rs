use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{CubicBezier, Transition, TravelGroup, use_travel};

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
fn TileArt(direction: &'static Direction, group: TravelGroup) -> impl IntoView {
    let part = group.part(direction.id.key());
    let travel = use_travel(part, ART_TRAVEL);
    view! {
        <span node_ref=travel.node() style=ART_STYLE class="block overflow-hidden">
            <DirectionArt direction=direction />
        </span>
    }
}

#[component]
fn DirectionTile(
    direction: &'static Direction,
    picked_id: Signal<Option<DirectionId>>,
    pressed: Signal<Option<&'static str>>,
    group: TravelGroup,
    on_pick: Callback<DirectionId>,
) -> impl IntoView {
    let id = direction.id;
    let is_picked = Memo::new(move |_| picked_id.get() == Some(id));
    let is_stepped_back = Memo::new(move |_| {
        let has_picked = picked_id.get().is_some();
        let is_this = is_picked.get();
        has_picked && !is_this
    });
    let is_pressed = Memo::new(move |_| pressed.get() == Some(id.press()));
    let classes = move || {
        let picked = is_picked.get();
        let stepped_back = is_stepped_back.get();
        let tone = tone_of(picked, stepped_back);
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[TILE, tone, press])
    };
    let art = move || {
        if is_picked.get() {
            return view! { <span class="bg-foreground/[0.06] block aspect-[4/3] w-full"></span> }
                .into_any();
        }
        view! { <TileArt direction=direction group=group /> }.into_any()
    };
    view! {
        <button
            type="button"
            data-direction-tile=id.key()
            aria-pressed=move || flag_of(is_picked.get())
            on:click=move |_| on_pick.run(id)
            class=classes
        >
            <span class="block overflow-hidden rounded-[10px]">{art}</span>
            <span class="px-1 text-[13px] font-medium">{direction.name}</span>
        </button>
    }
}

/// The four directions to start from. The picked one leaves an empty frame
/// behind, and the others step back.
#[component]
pub fn DirectionTiles(
    picked_id: Signal<Option<DirectionId>>,
    pressed: Signal<Option<&'static str>>,
    group: TravelGroup,
    on_pick: Callback<DirectionId>,
) -> impl IntoView {
    view! {
        <ul aria-label="Visual directions" class="grid grid-cols-2 gap-3">
            {DIRECTIONS
                .iter()
                .map(|direction| {
                    view! {
                        <li>
                            <DirectionTile
                                direction=direction
                                picked_id=picked_id
                                pressed=pressed
                                group=group
                                on_pick=on_pick
                            />
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
