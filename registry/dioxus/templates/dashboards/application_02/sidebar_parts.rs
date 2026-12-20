use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;
use ndekoui_dioxus::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{Entity, NavItem, PageId, Person};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 items-center gap-2 rounded-md px-2 text-left text-[13px] font-medium text-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

const INDICATOR_TRAVEL: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const INSTANT: Transition = Transition::Instant;

const TILE_XS: &str = "size-4 rounded-[4px]";

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

/// The one highlight of the active row. It travels from the old row to the new one.
#[component]
fn ActiveRowIndicator(group: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let indicator = use_travel(group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "bg-foreground/[0.07] absolute inset-0 rounded-md",
            "data-ndekoui-travel": indicator.mark(),
            onmounted: move |event| indicator.on_mounted(event),
        }
    }
}

/// The picture of a team: a gradient drawn from its name, in its colour.
#[component]
pub fn EntityTile(entity: &'static Entity) -> Element {
    rsx! {
        MeshTile { seed: entity.name, color: entity.color, class: TILE_XS }
    }
}

/// A person's face, drawn from their name.
#[component]
pub fn PersonAvatar(person: &'static Person, #[props(default)] class: &'static str) -> Element {
    rsx! {
        Avatar { class, seed: person.name }
    }
}

/// A page of the sidebar: its icon, its name and the count of what waits there. The active
/// row draws the highlight.
#[component]
pub fn NavRow(
    item: &'static NavItem,
    is_active: bool,
    indicator: TravelGroup,
    count: usize,
    on_select: EventHandler<PageId>,
) -> Element {
    let has_count = count > 0;
    let count_value = count as f64;
    rsx! {
        li {
            button {
                r#type: "button",
                aria_current: aria_current_of(is_active),
                onclick: move |_| on_select.call(item.id),
                class: NAV_ROW,
                if is_active {
                    ActiveRowIndicator { group: indicator }
                }
                {(item.icon)(IconProps::default())}
                span { class: "relative min-w-0 flex-1 truncate", "{item.label}" }
                if has_count {
                    MotionNumber {
                        value: count_value,
                        class: "text-muted-foreground text-xs font-normal",
                    }
                }
            }
        }
    }
}
