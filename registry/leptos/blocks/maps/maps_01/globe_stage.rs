use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};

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

/// A new hand-off starts its arc over, as React resets the drawing while
/// it renders.
fn drawing_now(stored: Drawing, drawing_id: Option<u32>, is_still: bool) -> Drawing {
    if stored.id == drawing_id {
        return stored;
    }
    let step = first_step_of(is_still);
    Drawing {
        id: drawing_id,
        step,
    }
}

/// Under reduced motion the globe arrives at once, as React settles it
/// while it renders.
fn settled_now(stored: Settled, key: String, location: GlobeLocation, is_still: bool) -> Settled {
    let is_turning = stored.key != key;
    let arrives_at_once = is_turning && is_still;
    if !arrives_at_once {
        return stored;
    }
    Settled { key, location }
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

/// The globe draws frames only while it turns, and an arc draws itself in a
/// few renders once the globe has nearly arrived. Between two beats nothing
/// here renders, and the globe stays still.
#[component]
pub fn GlobeStage(
    #[prop(into)] selected_id: Signal<RegionId>,
    #[prop(into)] handoff: Signal<Handoff>,
    #[prop(into)] drawing_id: Signal<Option<u32>>,
    #[prop(into)] facing: Signal<Facing>,
    /// False once a person turned the globe by hand.
    #[prop(into)]
    is_held: Signal<bool>,
    /// Nothing turns or draws while the block is off screen or the tab is
    /// hidden.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let facing_key = Memo::new(move |_| facing.with(facing_key_of));
    let target = Memo::new(move |_| facing.with(facing_location_of));
    let first_drawing = Drawing {
        id: drawing_id.get_untracked(),
        step: DRAW_STEPS,
    };
    let stored_drawing = RwSignal::new(first_drawing);
    let stored_settled = RwSignal::new(starting_view());
    let drawing = Memo::new(move |_| {
        let stored = stored_drawing.get();
        let id = drawing_id.get();
        let is_still = should_reduce_motion.get();
        drawing_now(stored, id, is_still)
    });
    let settled = Memo::new(move |_| {
        let stored = stored_settled.get();
        let key = facing_key.get();
        let location = target.get();
        let is_still = should_reduce_motion.get();
        settled_now(stored, key, location, is_still)
    });
    // The resets above are kept, so a later step grows from them.
    Effect::new(move |_| {
        let next = drawing.get();
        let is_kept = stored_drawing.get_untracked() == next;
        if !is_kept {
            stored_drawing.set(next);
        }
    });
    Effect::new(move |_| {
        let next = settled.get();
        let is_kept = stored_settled.with_untracked(|stored| *stored == next);
        if !is_kept {
            stored_settled.set(next);
        }
    });
    let is_turning = Memo::new(move |_| {
        let key = facing_key.get();
        settled.with(|settled| settled.key != key)
    });
    let route_key = Memo::new(move |_| handoff.with(handoff_key_of));
    let is_framed = Memo::new(move |_| {
        let route = route_key.get();
        let faces_route = facing_key.with(|key| *key == route);
        let has_arrived = settled.with(|settled| settled.key == route);
        let held = is_held.get();
        is_framed_of(held, faces_route, has_arrived)
    });
    let is_growing = Memo::new(move |_| {
        let current = drawing.get();
        let active = is_active.get();
        let framed = is_framed.get();
        is_growing_of(current, active, framed)
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let turning = is_turning.get();
        let active = is_active.get();
        let should_wait = turning && active;
        if !should_wait {
            return;
        }
        let key = facing_key.get();
        let location = target.get();
        let arrival = Settled { key, location };
        let timer = start_timeout(move || stored_settled.set(arrival), TURN_LEAD_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let current = drawing.get();
        if !is_growing.get() {
            return;
        }
        let next = grown(current);
        let timer = start_timeout(move || stored_drawing.set(next), STEP_MS);
        on_cleanup(move || timer.clear());
    });
    let markers = Signal::derive(move || {
        let previous = settled.with(|settled| settled.location);
        let selected = selected_id.get();
        let location = target.get();
        markers_of(selected, location, previous)
    });
    let arcs = Signal::derive(move || {
        let current = drawing.get();
        let framed = is_framed.get();
        handoff.with(|handoff| arcs_of(handoff, current, framed))
    });
    let focus = Signal::derive(move || {
        let held = is_held.get();
        let location = target.get();
        focus_of(held, location)
    });
    view! {
        <Globe
            markers=markers
            arcs=arcs
            focus=focus
            auto_rotate=false
            tilt=STARTING_TILT
            label=label
        />
    }
}
