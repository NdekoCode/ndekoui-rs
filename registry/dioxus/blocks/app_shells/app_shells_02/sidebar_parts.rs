use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;
use ndekoui_dioxus::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_dioxus::position::Side;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{Entity, NavItem, PageId, Person};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 items-center gap-2 rounded-md px-2 text-left text-[13px] font-medium text-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

const INDICATOR_TRAVEL: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const INSTANT: Transition = Transition::Instant;

/// The spring of the rail morph, the same as the width of the sidebar.
pub const MORPH_SPRING: Transition = Transition::spring(0.3, 0.0);

const COUNT_DOT: &str =
    "bg-primary ring-sidebar absolute -top-0.5 -right-0.5 size-1.5 rounded-full ring-2";

const TILE_XS: &str = "size-4 rounded-[4px]";

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
}

fn label_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "relative min-w-0 flex-1 truncate sr-only";
    }
    "relative min-w-0 flex-1 truncate"
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

/// The one highlight of the active row. It travels from the old row to the new one.
/// Its rounding is inline, as React keeps it on the element it morphs.
#[component]
fn ActiveRowIndicator(group: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let indicator = use_travel(group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            style: "border-radius:6px",
            class: "bg-foreground/[0.07] absolute inset-0",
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
/// row draws the highlight. On the rail only the icon shows, a dot stands for the count, and a
/// tooltip names the page.
#[component]
pub fn NavRow(
    item: &'static NavItem,
    is_active: bool,
    is_collapsed: bool,
    indicator: TravelGroup,
    count: usize,
    on_select: EventHandler<PageId>,
) -> Element {
    let has_count = count > 0;
    let shows_count = has_count && !is_collapsed;
    let shows_count_dot = has_count && is_collapsed;
    let count_value = count as f64;
    let label_class = label_class_of(is_collapsed);
    rsx! {
        li {
            Tooltip { disabled: !is_collapsed,
                TooltipTrigger {
                    plain: true,
                    aria_current: aria_current_of(is_active),
                    onclick: move |_| on_select.call(item.id),
                    class: NAV_ROW,
                    if is_active {
                        ActiveRowIndicator { group: indicator }
                    }
                    span { class: "relative flex",
                        {(item.icon)(IconProps::default())}
                        if shows_count_dot {
                            span { class: COUNT_DOT }
                        }
                    }
                    span { class: label_class,
                        "{item.label}"
                        if shows_count_dot {
                            span { ", {count}" }
                        }
                    }
                    if shows_count {
                        MotionNumber {
                            value: count_value,
                            class: "text-muted-foreground text-xs font-normal",
                        }
                    }
                }
                TooltipContent { side: Side::Right, class: "flex items-center gap-2",
                    "{item.label}"
                    if has_count {
                        span { class: "text-muted-foreground tabular-nums", "{count}" }
                    }
                }
            }
        }
    }
}
