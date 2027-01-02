use std::cell::Cell;
use std::rc::Rc;

use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::prelude::*;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};

use super::data::{RegionId, region_of};
use super::geo::{drawn_share_of, point_along};
use super::session::{
    Facing, Handoff, facing_key_of, facing_location_of, handoff_key_of, regions_in_view_of,
};

const TURN_LEAD_MS: u64 = 600;

const DRAW_STEPS: u32 = 6;

const STEP_MS: u64 = 50;

const PICKED_MARKER: f64 = 0.075;

const REGION_MARKER: f64 = 0.05;

const STARTING_TILT: f64 = 30.0;

const STARTING_LONGITUDE: f64 = -90.0;

#[derive(Clone, Debug, PartialEq)]
struct Settled {
    key: String,
    location: GlobeLocation,
}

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

fn first_step_of(should_reduce_motion: bool) -> u32 {
    if should_reduce_motion {
        return DRAW_STEPS;
    }
    0
}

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

fn clear_kept(kept: &Cell<Option<Timer>>) {
    if let Some(timer) = kept.take() {
        timer.clear();
    }
}

pub struct GlobeStage {
    key: Key,
    selected_id: RegionId,
    handoff: Handoff,
    drawing_id: Option<u32>,
    facing: Facing,
    is_held: bool,
    is_active: bool,
    label: String,
}

component!(GlobeStage);

#[allow(dead_code)]
impl GlobeStage {
    #[track_caller]
    pub fn new(selected_id: RegionId, handoff: Handoff, facing: Facing) -> Self {
        Self {
            key: Key::here(),
            selected_id,
            handoff,
            drawing_id: None,
            facing,
            is_held: false,
            is_active: false,
            label: String::new(),
        }
    }

    pub fn drawing_id(mut self, drawing_id: u32) -> Self {
        self.drawing_id = Some(drawing_id);
        self
    }

    pub fn is_held(mut self, is_held: bool) -> Self {
        self.is_held = is_held;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for GlobeStage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            selected_id,
            handoff,
            drawing_id,
            facing,
            is_held,
            is_active,
            label,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_still = should_reduce_motion();
        let redraws = use_signal(window, cx, || 0_u32);
        let _ = redraws();
        let redraw = move || {
            let next = redraws.peek().wrapping_add(1);
            redraws.set(next);
        };
        let facing_key = facing_key_of(&facing);
        let target = facing_location_of(&facing);
        let settled = use_hook(window, cx, || CopyValue::new(starting_view()));
        let first_drawing = Drawing {
            id: drawing_id,
            step: DRAW_STEPS,
        };
        let drawing = use_hook(window, cx, || CopyValue::new(first_drawing));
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
        let turn_timer = use_hook(window, cx, || Rc::new(Cell::new(None::<Timer>)));
        let growth_timer = use_hook(window, cx, || Rc::new(Cell::new(None::<Timer>)));
        let turn_redraw = redraw;
        use_reactive_effect(
            window,
            cx,
            (is_turning, is_active, facing_key.clone(), target),
            move |(is_turning, is_active, facing_key, target)| {
                clear_kept(&turn_timer);
                let should_wait = is_turning && is_active;
                if !should_wait {
                    return;
                }
                let arrival = Settled {
                    key: facing_key,
                    location: target,
                };
                let arrived_redraw = turn_redraw;
                let timer = start_timeout(
                    move || {
                        settled.set(arrival);
                        arrived_redraw();
                    },
                    TURN_LEAD_MS,
                );
                turn_timer.set(Some(timer));
            },
        );
        use_reactive_effect(window, cx, (is_growing, step), move |(is_growing, step)| {
            clear_kept(&growth_timer);
            let is_due = is_growing && step < DRAW_STEPS;
            if !is_due {
                return;
            }
            let grown_redraw = redraw;
            let timer = start_timeout(
                move || {
                    let current = *drawing.peek();
                    let next = grown(current);
                    drawing.set(next);
                    grown_redraw();
                },
                STEP_MS,
            );
            growth_timer.set(Some(timer));
        });
        let markers = markers_of(selected_id, target, current_settled.location);
        let arcs = arcs_of(&handoff, current_drawing, is_framed);
        let focus = focus_of(is_held, target);
        Globe::new()
            .markers(markers)
            .arcs(arcs)
            .focus(focus)
            .auto_rotate(false)
            .tilt(STARTING_TILT)
            .label(label)
    }
}
