use gpui::{PathBuilder, Point, Size, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage, add_circle};

use super::parts::demo_band::DemoBand;
use super::parts::hue::use_hue_cycle;
use super::parts::math::{clamp, share_of, towards};
use super::parts::seeded::Seeded;
use crate::components::ui::button::Button;

const DEFAULT_DENSITY: f64 = 1.0;

const AREA_PER_NODE: f64 = 12000.0;

const MIN_NODES: f64 = 10.0;

const MAX_NODES: f64 = 140.0;

const LINK_PX: f64 = 130.0;

const LINK_ALPHA: f64 = 0.26;

const NODE_ALPHA: f64 = 0.7;

const NODE_RADIUS: f32 = 1.6;

const MIN_SPEED_PX: f64 = 4.0;

const MAX_SPEED_PX: f64 = 10.0;

const POINTER_REACH_PX: f64 = 190.0;

const POINTER_ALPHA: f64 = 0.5;

const POINTER_PULL_PX: f64 = 7.0;

const POINTER_RADIUS: f32 = 2.4;

const PRESENCE_EASE_S: f64 = 0.2;

const GONE: f64 = 0.01;

const SEED: u32 = 8;

/// Links of about the same strength are painted as one path.
const STRENGTHS: usize = 12;

struct Node {
    place: Point<f64>,
    speed: Point<f64>,
}

/// Lines sorted by how strong they are.
struct Links {
    lines: [Vec<(Point<f64>, Point<f64>)>; STRENGTHS],
}

impl Links {
    fn new() -> Self {
        Self {
            lines: std::array::from_fn(|_| Vec::new()),
        }
    }

    fn add(&mut self, from: Point<f64>, to: Point<f64>, nearness: f64) {
        if nearness <= 0.0 {
            return;
        }
        let rank = (nearness * STRENGTHS as f64) as usize;
        let rank = rank.min(STRENGTHS - 1);
        self.lines[rank].push((from, to));
    }

    fn paint(self, pen: &mut Pen<'_>, color: Hsla, full_alpha: f64) {
        for (rank, lines) in self.lines.into_iter().enumerate() {
            let nearness = (rank as f64 + 0.5) / STRENGTHS as f64;
            let alpha = nearness * full_alpha;
            let mut path = PathBuilder::stroke(pen.hairline());
            for (from, to) in lines {
                path.move_to(pen.at(from.x, from.y));
                path.line_to(pen.at(to.x, to.y));
            }
            pen.path(path, color.opacity(alpha as f32));
        }
    }
}

struct NodeField {
    density: f64,
    is_still: bool,
    room: Size<f64>,
    nodes: Vec<Node>,
    pointer: Point<f64>,
    has_pointer: bool,
    presence: f64,
    random: Seeded,
}

fn distance_between(from: Point<f64>, to: Point<f64>) -> f64 {
    let across = to.x - from.x;
    let down = to.y - from.y;
    across.hypot(down)
}

/// The next place, and the speed, which turns around at both ends.
fn drifted(place: f64, speed: f64, extent: f64, seconds: f64) -> (f64, f64) {
    let moved = place + speed * seconds;
    let is_outside = moved < 0.0 || moved > extent;
    let kept = clamp(moved, 0.0, extent);
    if is_outside {
        return (kept, -speed);
    }
    (kept, speed)
}

impl NodeField {
    fn new(density: f64) -> Self {
        Self {
            density: density.max(0.0),
            is_still: false,
            room: Size::default(),
            nodes: Vec::new(),
            pointer: Point::default(),
            has_pointer: false,
            presence: 0.0,
            random: Seeded::new(SEED),
        }
    }

    fn wanted_count(&self) -> usize {
        let area = self.room.width * self.room.height;
        let exact = area / AREA_PER_NODE * self.density;
        clamp(exact.round(), MIN_NODES, MAX_NODES) as usize
    }

    fn new_node(&mut self) -> Node {
        let heading = self.random.next() * std::f64::consts::TAU;
        let spread = self.random.next() * (MAX_SPEED_PX - MIN_SPEED_PX);
        let speed = MIN_SPEED_PX + spread;
        let x = self.random.next() * self.room.width;
        let y = self.random.next() * self.room.height;
        Node {
            place: point(x, y),
            speed: point(heading.cos() * speed, heading.sin() * speed),
        }
    }

    /// The pointer draws the nodes a little to itself.
    fn shown_place_of(&self, node: &Node) -> Point<f64> {
        let is_pointer_gone = self.presence < GONE;
        if is_pointer_gone {
            return node.place;
        }
        let distance = distance_between(node.place, self.pointer);
        let nearness = nearness_at(distance, POINTER_REACH_PX);
        let strength = nearness * nearness * self.presence;
        let wanted = strength * POINTER_PULL_PX;
        let pull = distance.min(wanted);
        let share = pull / distance.max(1.0);
        let x = towards(node.place.x, self.pointer.x, share);
        let y = towards(node.place.y, self.pointer.y, share);
        point(x, y)
    }

    fn paint_links(&self, pen: &mut Pen<'_>, places: &[Point<f64>]) {
        let mut links = Links::new();
        for (index, first) in places.iter().enumerate() {
            for second in &places[index + 1..] {
                let distance = distance_between(*first, *second);
                let nearness = nearness_at(distance, LINK_PX);
                links.add(*first, *second, nearness);
            }
        }
        links.paint(pen, theme().foreground, LINK_ALPHA);
    }

    fn paint_pointer(&self, pen: &mut Pen<'_>, places: &[Point<f64>]) {
        let is_pointer_gone = self.presence < GONE;
        if is_pointer_gone {
            return;
        }
        let mut links = Links::new();
        for (node, place) in self.nodes.iter().zip(places) {
            let distance = distance_between(node.place, self.pointer);
            let nearness = nearness_at(distance, POINTER_REACH_PX);
            links.add(self.pointer, *place, nearness);
        }
        links.paint(pen, pen.ink, POINTER_ALPHA * self.presence);
        let alpha = self.presence * NODE_ALPHA;
        let mut dot = PathBuilder::fill();
        let center = pen.at(self.pointer.x, self.pointer.y);
        add_circle(&mut dot, center, px(POINTER_RADIUS));
        pen.path(dot, pen.ink.opacity(alpha as f32));
    }
}

fn nearness_at(distance: f64, reach: f64) -> f64 {
    let farness = distance / reach;
    let nearness = 1.0 - farness;
    nearness.max(0.0)
}

fn paint_nodes(pen: &mut Pen<'_>, places: &[Point<f64>]) {
    let mut dots = PathBuilder::fill();
    for place in places {
        add_circle(&mut dots, pen.at(place.x, place.y), px(NODE_RADIUS));
    }
    pen.path(dots, pen.ink.opacity(NODE_ALPHA as f32));
}

impl Scene for NodeField {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        self.has_pointer = false;
        self.presence = 0.0;
        let count = self.wanted_count();
        self.nodes.truncate(count);
        while self.nodes.len() < count {
            let node = self.new_node();
            self.nodes.push(node);
        }
        for node in &mut self.nodes {
            node.place.x = clamp(node.place.x, 0.0, room.width);
            node.place.y = clamp(node.place.y, 0.0, room.height);
        }
    }

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        let room = self.room;
        for node in &mut self.nodes {
            let (x, speed_x) = drifted(node.place.x, node.speed.x, room.width, seconds);
            let (y, speed_y) = drifted(node.place.y, node.speed.y, room.height, seconds);
            node.place = point(x, y);
            node.speed = point(speed_x, speed_y);
        }
        let goal = f64::from(u8::from(self.has_pointer));
        let share = share_of(seconds, PRESENCE_EASE_S);
        self.presence = towards(self.presence, goal, share);
        Pace::Frame
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let places: Vec<Point<f64>> = self
            .nodes
            .iter()
            .map(|node| self.shown_place_of(node))
            .collect();
        self.paint_links(pen, &places);
        self.paint_pointer(pen, &places);
        paint_nodes(pen, &places);
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.pointer = at;
        self.has_pointer = true;
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
    }
}

pub struct Background08 {
    key: Key,
}

component!(Background08);
ndekoui_gpui::default_new!(Background08);

impl Background08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || {
            CopyValue::new(NodeField::new(DEFAULT_DENSITY))
        });
        let hue = Look::new().text_color(cycle.hue());
        DemoBand::new()
            .title("Nodes that link when they come close")
            .background(Stage::new(scene).is_interactive(true).look(hue))
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
