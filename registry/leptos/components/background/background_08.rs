use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use leptos::prelude::*;

use super::parts::demo_band::DemoBand;
use super::parts::frame_loop::{AT_REST, NEXT_FRAME};
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use super::parts::math::{Point, clamp, share_of, towards};
use super::parts::seeded::random_of;
use super::parts::stage::{Scene, SharedScene};
use super::parts::stage_canvas::StageCanvas;
use super::parts::surface::{Inks, Pen, Surface, wipe_surface};
use crate::components::ui::button::Button;

/// One node for this many square pixels: a modest count, whatever the size
/// of the box.
const AREA_PER_NODE: f64 = 12000.0;

const MIN_NODES: usize = 10;

/// Every pair of nodes is compared each frame, so the count has a ceiling.
const MAX_NODES: usize = 140;

const LINK_PX: f64 = 130.0;

/// The ink of a link between two nodes that touch. It falls to nothing at
/// the reach of a link.
const LINK_ALPHA: f64 = 0.26;

const NODE_ALPHA: f64 = 0.7;

const NODE_RADIUS: f64 = 1.6;

const MIN_SPEED_PX: f64 = 4.0;

const MAX_SPEED_PX: f64 = 10.0;

const SPEED_SPREAD_PX: f64 = MAX_SPEED_PX - MIN_SPEED_PX;

const POINTER_REACH_PX: f64 = 190.0;

const POINTER_ALPHA: f64 = 0.5;

/// A node near the pointer is drawn this much closer to it, as if the
/// pointer tugged at the web.
const POINTER_PULL_PX: f64 = 7.0;

const POINTER_RADIUS: f64 = 2.4;

const PRESENCE_EASE_S: f64 = 0.2;

const GONE: f64 = 0.01;

const FULL_TURN: f64 = TAU;

const SEED: u32 = 8;

/// The nodes, where they are drawn, and the pointer that joins them.
struct Web {
    density: f64,
    is_still: bool,
    inks: Inks,
    width: f64,
    height: f64,
    count: usize,
    x: Vec<f64>,
    y: Vec<f64>,
    speed_x: Vec<f64>,
    speed_y: Vec<f64>,
    /// Where each node is drawn: its place, tugged towards the pointer.
    shown_x: Vec<f64>,
    shown_y: Vec<f64>,
    pointer: Point,
    has_pointer: bool,
    /// How much the pointer is there, from 0 to 1: it fades in and out.
    presence: f64,
    random: Box<dyn FnMut() -> f64>,
}

fn web_of(density: f64) -> Web {
    Web {
        density: density.max(0.0),
        is_still: false,
        inks: Inks::default(),
        width: 0.0,
        height: 0.0,
        count: 0,
        x: vec![0.0; MAX_NODES],
        y: vec![0.0; MAX_NODES],
        speed_x: vec![0.0; MAX_NODES],
        speed_y: vec![0.0; MAX_NODES],
        shown_x: vec![0.0; MAX_NODES],
        shown_y: vec![0.0; MAX_NODES],
        pointer: Point { x: 0.0, y: 0.0 },
        has_pointer: false,
        presence: 0.0,
        random: Box::new(random_of(SEED)),
    }
}

fn count_for(web: &Web) -> usize {
    let area = web.width * web.height;
    if area == 0.0 {
        return 0;
    }
    let roomy = area / AREA_PER_NODE;
    let exact = roomy * web.density;
    let whole = exact.round();
    let fewest = MIN_NODES as f64;
    let most = MAX_NODES as f64;
    let count = clamp(whole, fewest, most);
    count as usize
}

fn place_node(web: &mut Web, index: usize) {
    let heading = (web.random)() * FULL_TURN;
    let spread = (web.random)() * SPEED_SPREAD_PX;
    let speed = MIN_SPEED_PX + spread;
    web.x[index] = (web.random)() * web.width;
    web.y[index] = (web.random)() * web.height;
    web.speed_x[index] = heading.cos() * speed;
    web.speed_y[index] = heading.sin() * speed;
}

/// A node already in the box keeps its place, brought inside the new
/// edges; only the new ones are placed at random.
fn lay_web(web: &mut Web, surface: &Surface, is_still: bool) {
    web.width = surface.width;
    web.height = surface.height;
    web.is_still = is_still;
    web.has_pointer = false;
    web.presence = 0.0;
    let count = count_for(web);
    for index in 0..count {
        let is_new = index >= web.count;
        if is_new {
            place_node(web, index);
        }
        web.x[index] = clamp(web.x[index], 0.0, web.width);
        web.y[index] = clamp(web.y[index], 0.0, web.height);
    }
    web.count = count;
}

/// A node that would leave the box turns back from its edge.
fn drift_along(places: &mut [f64], speeds: &mut [f64], index: usize, extent: f64, seconds: f64) {
    let travel = speeds[index] * seconds;
    let moved = places[index] + travel;
    let is_outside = moved < 0.0 || moved > extent;
    if is_outside {
        speeds[index] = -speeds[index];
    }
    places[index] = clamp(moved, 0.0, extent);
}

fn move_nodes(web: &mut Web, seconds: f64) {
    for index in 0..web.count {
        drift_along(&mut web.x, &mut web.speed_x, index, web.width, seconds);
        drift_along(&mut web.y, &mut web.speed_y, index, web.height, seconds);
    }
}

fn follow_pointer(web: &mut Web, seconds: f64) {
    let share = share_of(seconds, PRESENCE_EASE_S);
    let is_there = u8::from(web.has_pointer);
    let goal = f64::from(is_there);
    web.presence = towards(web.presence, goal, share);
}

fn nearness_at(distance: f64) -> f64 {
    let farness = distance / POINTER_REACH_PX;
    let nearness = 1.0 - farness;
    nearness.max(0.0)
}

fn nearness_of(web: &Web, index: usize) -> f64 {
    let offset_x = web.pointer.x - web.x[index];
    let offset_y = web.pointer.y - web.y[index];
    let distance = offset_x.hypot(offset_y);
    nearness_at(distance)
}

/// A node is drawn at its place, tugged towards the pointer the closer it
/// is, and never past it.
fn place_shown(web: &mut Web, index: usize) {
    let x = web.x[index];
    let y = web.y[index];
    web.shown_x[index] = x;
    web.shown_y[index] = y;
    let is_pointer_gone = web.presence < GONE;
    if is_pointer_gone {
        return;
    }
    let offset_x = web.pointer.x - x;
    let offset_y = web.pointer.y - y;
    let distance = offset_x.hypot(offset_y);
    let nearness = nearness_at(distance);
    let eased = nearness * nearness;
    let strength = eased * web.presence;
    let wanted = strength * POINTER_PULL_PX;
    let pull = distance.min(wanted);
    let reach = distance.max(1.0);
    let share = pull / reach;
    let pulled_x = offset_x * share;
    let pulled_y = offset_y * share;
    web.shown_x[index] = x + pulled_x;
    web.shown_y[index] = y + pulled_y;
}

fn stroke_link(pen: &Pen, from: Point, to: Point, alpha: f64) {
    pen.set_alpha(alpha);
    pen.begin_path();
    pen.move_to(from.x, from.y);
    pen.line_to(to.x, to.y);
    pen.stroke();
}

fn shown_of(web: &Web, index: usize) -> Point {
    let x = web.shown_x[index];
    let y = web.shown_y[index];
    Point { x, y }
}

/// Two nodes link when they come close: the closer they are, the more ink
/// the link takes.
fn draw_link_between(pen: &Pen, web: &Web, first: usize, second: usize) {
    let offset_x = web.shown_x[second] - web.shown_x[first];
    let offset_y = web.shown_y[second] - web.shown_y[first];
    let is_far_across = offset_x.abs() > LINK_PX;
    let is_far_down = offset_y.abs() > LINK_PX;
    if is_far_across || is_far_down {
        return;
    }
    let distance = offset_x.hypot(offset_y);
    let farness = distance / LINK_PX;
    let nearness = 1.0 - farness;
    if nearness <= 0.0 {
        return;
    }
    let alpha = nearness * LINK_ALPHA;
    let from = shown_of(web, first);
    let to = shown_of(web, second);
    stroke_link(pen, from, to, alpha);
}

fn draw_links(pen: &Pen, web: &Web) {
    pen.set_stroke(&web.inks.line);
    for first in 0..web.count {
        let next = first + 1;
        for second in next..web.count {
            draw_link_between(pen, web, first, second);
        }
    }
}

/// The pointer joins as a node: it links to its neighbours in the hue and
/// fades in and out.
fn draw_pointer(pen: &Pen, web: &Web) {
    let is_pointer_gone = web.presence < GONE;
    if is_pointer_gone {
        return;
    }
    let pointer = web.pointer;
    let full_alpha = POINTER_ALPHA * web.presence;
    pen.set_stroke(&web.inks.hue);
    for index in 0..web.count {
        let nearness = nearness_of(web, index);
        if nearness > 0.0 {
            let alpha = nearness * full_alpha;
            let node = shown_of(web, index);
            stroke_link(pen, pointer, node, alpha);
        }
    }
    let alpha = web.presence * NODE_ALPHA;
    pen.set_fill(&web.inks.hue);
    pen.set_alpha(alpha);
    pen.begin_path();
    pen.arc(pointer.x, pointer.y, POINTER_RADIUS, 0.0, FULL_TURN);
    pen.fill();
}

/// Every node goes in one path, filled once.
fn draw_nodes(pen: &Pen, web: &Web) {
    pen.set_fill(&web.inks.hue);
    pen.set_alpha(NODE_ALPHA);
    pen.begin_path();
    for index in 0..web.count {
        let x = web.shown_x[index];
        let y = web.shown_y[index];
        let start = x + NODE_RADIUS;
        pen.move_to(start, y);
        pen.arc(x, y, NODE_RADIUS, 0.0, FULL_TURN);
    }
    pen.fill();
}

fn draw_web(web: &mut Web, surface: &Surface) {
    let pen = &surface.pen;
    let hairline = 1.0 / surface.pixel_ratio;
    wipe_surface(surface);
    for index in 0..web.count {
        place_shown(web, index);
    }
    pen.set_line_width(hairline);
    draw_links(pen, web);
    draw_pointer(pen, web);
    draw_nodes(pen, web);
}

/// The nodes never rest: each frame moves them and draws the whole web.
fn step_web(web: &mut Web, surface: &Surface, seconds: f64) -> f64 {
    if web.is_still {
        return AT_REST;
    }
    move_nodes(web, seconds);
    follow_pointer(web, seconds);
    draw_web(web, surface);
    NEXT_FRAME
}

impl Scene for Web {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        lay_web(self, surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        draw_web(self, surface);
    }

    fn step(&mut self, surface: &Surface, seconds: f64, _now: f64) -> f64 {
        step_web(self, surface, seconds)
    }

    fn pointer_moved(&mut self, x: f64, y: f64) {
        self.pointer.x = x;
        self.pointer.y = y;
        self.has_pointer = true;
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
    }
}

/// Nodes that link when they come close, with a button that steps the hue.
#[component]
pub fn Background08() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="Nodes that link when they come close"
            background=move || view! { <NodeField hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

/// Nodes that drift on one canvas and link with a hairline when two of
/// them come close: the closer they are, the more ink the link takes. The
/// pointer joins as a node, links to its neighbours in the hue and tugs
/// them a little. It fills its parent, which must be positioned. Under
/// reduced motion the nodes stand still, their links drawn.
#[component]
fn NodeField(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// nodes and the pointer's links wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// How many nodes for the size of the box: 1 is the usual count, 2 is
    /// twice as many.
    #[prop(default = 1.0)]
    density: f64,
    /// The pointer joins the web. Without it, the nodes only drift.
    #[prop(default = true)]
    interactive: bool,
) -> impl IntoView {
    let web = web_of(density);
    let scene: SharedScene = Rc::new(RefCell::new(web));
    view! { <StageCanvas scene=scene hue=hue is_interactive=interactive class=class /> }
}
