use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{HtmlDivElement, HtmlElement};
use ndekoui_leptos::effect::{Timer, start_timeout};

use super::loops::land_transitions;
use super::pointer::{PointerHandlers, PointerWatch};
use super::showing::use_showing;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy)]
pub struct AimOptions {
    pub waypoints: &'static [Aim],
    pub step_ms: u64,
    pub glide_ms: f64,
    pub follow_ms: f64,
    pub is_interactive: bool,
    pub on_aim: fn(&HtmlElement, Aim, f64, bool),
}

struct Walk {
    host: HtmlElement,
    options: AimOptions,
    first: Aim,
    index: usize,
    latest: Aim,
    timer: Option<Timer>,
    is_showing: bool,
    pointer: Option<PointerWatch>,
}

type SharedWalk = Rc<RefCell<Walk>>;

type StoredWalk = StoredValue<Option<SharedWalk>, LocalStorage>;

pub fn use_aim(host: NodeRef<Div>, options: AimOptions, is_on: Signal<bool>) {
    let is_showing = use_showing(host);
    let walk: StoredWalk = StoredValue::new_local(None);
    Effect::new(move |_| {
        let should_walk = is_on.get();
        let showing = is_showing.get();
        if !should_walk {
            end_walk(walk);
            return;
        }
        let Some(element) = host.get() else {
            return;
        };
        let current = walk_of(walk, element, options);
        let Some(current) = current else {
            return;
        };
        follow_showing(&current, showing);
    });
    on_cleanup(move || end_walk(walk));
}

pub fn use_hue_on(host: NodeRef<Div>, hue: Signal<String>) {
    Effect::new(move |_| {
        let hue = hue.get();
        let Some(element) = host.get() else {
            return;
        };
        let style = HtmlElement::style(&element);
        let _ = style.set_property("color", &hue);
    });
}

fn walk_of(walk: StoredWalk, element: HtmlDivElement, options: AimOptions) -> Option<SharedWalk> {
    let existing = walk.with_value(Clone::clone);
    if existing.is_some() {
        return existing;
    }
    let first = options.waypoints.first().copied()?;
    let host: HtmlElement = element.into();
    let started = Walk {
        host,
        options,
        first,
        index: 0,
        latest: first,
        timer: None,
        is_showing: false,
        pointer: None,
    };
    let started = Rc::new(RefCell::new(started));
    let kept = started.clone();
    walk.set_value(Some(kept));
    Some(started)
}

fn end_walk(walk: StoredWalk) {
    let ended = walk.try_update_value(Option::take).flatten();
    let Some(ended) = ended else {
        return;
    };
    hide(&ended);
}

fn follow_showing(walk: &SharedWalk, showing: bool) {
    let was_showing = walk.borrow().is_showing;
    let is_same = was_showing == showing;
    if is_same {
        return;
    }
    if showing {
        show(walk);
        return;
    }
    hide(walk);
}

fn send(walk: &SharedWalk, aim: Aim, duration_ms: f64, is_following: bool) {
    let state = walk.borrow();
    let on_aim = state.options.on_aim;
    on_aim(&state.host, aim, duration_ms, is_following);
}

fn clear_step(walk: &SharedWalk) {
    let timer = walk.borrow_mut().timer.take();
    if let Some(timer) = timer {
        timer.clear();
    }
}

fn step_on(walk: &SharedWalk) {
    let mut state = walk.borrow_mut();
    let waypoints = state.options.waypoints;
    let next = state.index + 1;
    state.index = next % waypoints.len();
    let waypoint = waypoints.get(state.index).copied();
    let latest = waypoint.unwrap_or(state.first);
    state.latest = latest;
    let glide_ms = state.options.glide_ms;
    let step_ms = state.options.step_ms;
    drop(state);
    send(walk, latest, glide_ms, false);
    let stepping = walk.clone();
    let timer = start_timeout(move || step_on(&stepping), step_ms);
    walk.borrow_mut().timer = Some(timer);
}

fn follow(walk: &SharedWalk, x: f64, y: f64) {
    clear_step(walk);
    let mut state = walk.borrow_mut();
    let width = f64::from(state.host.offset_width());
    let height = f64::from(state.host.offset_height());
    let across = x / width;
    let down = y / height;
    let latest = Aim { x: across, y: down };
    state.latest = latest;
    let follow_ms = state.options.follow_ms;
    drop(state);
    send(walk, latest, follow_ms, true);
}

fn release(walk: &SharedWalk) {
    let is_showing = walk.borrow().is_showing;
    if is_showing {
        step_on(walk);
    }
}

fn pointer_of(walk: &SharedWalk, host: HtmlElement) -> PointerWatch {
    let moving = walk.clone();
    let leaving = walk.clone();
    let handlers = PointerHandlers {
        on_move: Box::new(move |x, y| follow(&moving, x, y)),
        on_leave: Box::new(move || release(&leaving)),
    };
    PointerWatch::start(host, handlers)
}

fn show(walk: &SharedWalk) {
    let mut state = walk.borrow_mut();
    state.is_showing = true;
    let is_interactive = state.options.is_interactive;
    let host = state.host.clone();
    drop(state);
    if is_interactive {
        let pointer = pointer_of(walk, host);
        walk.borrow_mut().pointer = Some(pointer);
    }
    step_on(walk);
}

fn hide(walk: &SharedWalk) {
    walk.borrow_mut().is_showing = false;
    clear_step(walk);
    let pointer = walk.borrow_mut().pointer.take();
    drop(pointer);
    let state = walk.borrow();
    let latest = state.latest;
    let host = state.host.clone();
    drop(state);
    send(walk, latest, 0.0, false);
    land_transitions(&host);
}
