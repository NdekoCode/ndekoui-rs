use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::schedule_update;
use dioxus::prelude::*;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::motion_globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};

use super::data::{RegionId, region_of};
use super::geo::{drawn_share_of, point_along};
use super::session::{
    Facing, Handoff, facing_key_of, facing_location_of, handoff_key_of, regions_in_view_of,
};

/// The globe has come most of the way to a new view this long after it
/// starts to turn.
const TURN_LEAD_MS: u64 = 600;

/// An arc draws itself in a few steps, one render each, while the globe
/// settles: never one render a frame.
const DRAW_STEPS: u32 = 6;

const STEP_MS: u64 = 50;

const PICKED_MARKER: f64 = 0.075;

const REGION_MARKER: f64 = 0.05;

/// Close to the latitude of the views, so the globe barely tilts when it
/// first faces one.
const STARTING_TILT: f64 = 30.0;

/// The meridian the globe starts on, ninety degrees west.
const STARTING_LONGITUDE: f64 = -90.0;

#[derive(Clone, Debug, PartialEq)]
struct Settled {
    key: String,
    location: GlobeLocation,
}

/// The globe starts on the meridian ninety degrees west, tilted as asked,
/// and still has to turn to its first view: even the first arc waits for
/// it.
fn starting_view() -> Settled {
    Settled {
        key: String::new(),
        location: (STARTING_TILT, STARTING_LONGITUDE),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawing {
    id: Option<u32>,
    step: u32,
}

fn marker_size_of(is_picked: bool) -> f64 {
    if is_picked {
        return PICKED_MARKER;
    }
    REGION_MARKER
}

/// Only the regions near the centre of the view the globe leaves and of the
/// one it turns to.
fn markers_of(
    selected_id: RegionId,
    target: GlobeLocation,
    previous: GlobeLocation,
) -> Vec<GlobeMarker> {
    let regions = regions_in_view_of(target, previous);
    regions
        .iter()
        .map(|region| {
            let is_picked = region.id == selected_id;
            let size = marker_size_of(is_picked);
            let label = format!("{}, {}", region.name, region.place);
            GlobeMarker {
                location: region.location,
                size: Some(size),
                label: Some(label),
            }
        })
        .collect()
}

fn arc_of(handoff: &Handoff, drawing: Drawing) -> Option<GlobeArc> {
    let from = region_of(handoff.from).location;
    let to = region_of(handoff.to).location;
    let is_drawing = Some(handoff.id) == drawing.id;
    let is_drawn = drawing.step >= DRAW_STEPS;
    let is_whole = !is_drawing || is_drawn;
    if is_whole {
        return Some(GlobeArc { from, to });
    }
    if drawing.step == 0 {
        return None;
    }
    let progress = f64::from(drawing.step) / f64::from(DRAW_STEPS);
    let share = drawn_share_of(progress);
    let end = point_along(from, to, share);
    Some(GlobeArc { from, to: end })
}

/// The arc of the last hand-off, only while the globe faces its route:
/// from elsewhere it would cross the rim.
fn arcs_of(handoff: &Handoff, drawing: Drawing, is_framed: bool) -> Vec<GlobeArc> {
    if !is_framed {
        return Vec::new();
    }
    let arc = arc_of(handoff, drawing);
    arc.into_iter().collect()
}

fn grown(drawing: Drawing) -> Drawing {
    let next = drawing.step + 1;
    let step = next.min(DRAW_STEPS);
    Drawing {
        id: drawing.id,
        step,
    }
}

/// Under reduced motion an arc is whole as soon as its hand-off happens.
fn first_step_of(should_reduce_motion: bool) -> u32 {
    if should_reduce_motion {
        return DRAW_STEPS;
    }
    0
}

/// A globe a person turned by hand stays where they left it until a region
/// is picked again.
fn focus_of(is_held: bool, target: GlobeLocation) -> Option<GlobeLocation> {
    if is_held {
        return Some(target);
    }
    None
}

fn is_framed_of(is_held: bool, faces_route: bool, has_arrived: bool) -> bool {
    let is_in_place = faces_route && has_arrived;
    is_held && is_in_place
}

fn is_growing_of(drawing: Drawing, is_active: bool, is_framed: bool) -> bool {
    let has_drawing = drawing.id.is_some();
    let is_unfinished = drawing.step < DRAW_STEPS;
    let is_drawing = has_drawing && is_unfinished;
    let can_draw = is_active && is_framed;
    can_draw && is_drawing
}

/// Stops the timer `kept` holds, if any.
fn clear_kept(kept: &Cell<Option<Timer>>) {
    if let Some(timer) = kept.take() {
        timer.clear();
    }
}

/// The globe draws frames only while it turns, and an arc draws itself in a
/// few renders once the globe has nearly arrived. Between two beats nothing
/// here renders, and the globe stays still.
#[component]
pub fn GlobeStage(
    selected_id: RegionId,
    handoff: Handoff,
    drawing_id: Option<u32>,
    facing: Facing,
    /// False once a person turned the globe by hand.
    is_held: bool,
    /// Nothing turns or draws while the block is off screen or the tab is
    /// hidden.
    is_active: bool,
    #[props(into)] label: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let redraw = use_hook(schedule_update);
    let facing_key = facing_key_of(&facing);
    let target = facing_location_of(&facing);
    let mut settled = use_hook(|| CopyValue::new(starting_view()));
    let first_drawing = Drawing {
        id: drawing_id,
        step: DRAW_STEPS,
    };
    let mut drawing = use_hook(|| CopyValue::new(first_drawing));
    // A new hand-off starts its arc over, and under reduced motion the
    // globe arrives at once: both follow the render, as React's state set
    // during render does.
    let is_new_drawing = drawing.peek().id != drawing_id;
    if is_new_drawing {
        let step = first_step_of(is_still);
        drawing.set(Drawing {
            id: drawing_id,
            step,
        });
    }
    let was_turning = settled.peek().key != facing_key;
    let arrives_at_once = was_turning && is_still;
    if arrives_at_once {
        settled.set(Settled {
            key: facing_key.clone(),
            location: target,
        });
    }
    let current_settled = Settled::clone(&settled.peek());
    let current_drawing = *drawing.peek();
    let is_turning = current_settled.key != facing_key;
    let route_key = handoff_key_of(&handoff);
    let faces_route = facing_key == route_key;
    let has_arrived = current_settled.key == route_key;
    let is_framed = is_framed_of(is_held, faces_route, has_arrived);
    let is_growing = is_growing_of(current_drawing, is_active, is_framed);
    let step = current_drawing.step;
    let turn_timer = use_hook(|| Rc::new(Cell::new(None::<Timer>)));
    let growth_timer = use_hook(|| Rc::new(Cell::new(None::<Timer>)));
    let turn_redraw = redraw.clone();
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_turning,
                              is_active,
                              facing_key,
                              target| {
        clear_kept(&turn_timer);
        let should_wait = is_turning && is_active;
        if !should_wait {
            return;
        }
        let arrival = Settled {
            key: facing_key,
            location: target,
        };
        let arrived_redraw = turn_redraw.clone();
        let timer = start_timeout(
            move || {
                let mut settled = settled;
                settled.set(arrival);
                arrived_redraw();
            },
            TURN_LEAD_MS,
        );
        turn_timer.set(Some(timer));
    }));
    use_effect(use_reactive!(|is_growing, step| {
        clear_kept(&growth_timer);
        let is_due = is_growing && step < DRAW_STEPS;
        if !is_due {
            return;
        }
        let grown_redraw = redraw.clone();
        let timer = start_timeout(
            move || {
                let mut drawing = drawing;
                let current = *drawing.peek();
                let next = grown(current);
                drawing.set(next);
                grown_redraw();
            },
            STEP_MS,
        );
        growth_timer.set(Some(timer));
    }));
    let markers = markers_of(selected_id, target, current_settled.location);
    let arcs = arcs_of(&handoff, current_drawing, is_framed);
    let focus = focus_of(is_held, target);
    rsx! {
        Globe {
            markers,
            arcs,
            focus,
            auto_rotate: false,
            tilt: STARTING_TILT,
            label,
        }
    }
}
