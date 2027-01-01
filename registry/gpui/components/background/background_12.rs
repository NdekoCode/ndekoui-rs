use gpui::{PathBuilder, Point, Size, point};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::demo_band::DemoBand;
use super::parts::hue::default_hue;
use super::parts::math::{clamp, share_of, smoothstep, towards};
use super::parts::seeded::Seeded;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::ui::button::Button;

const DEFAULT_COUNT: f64 = 9.0;

const MIN_COUNT: f64 = 3.0;

const MAX_COUNT: f64 = 16.0;

const SAMPLES: usize = 48;

const LAST_SAMPLE: usize = SAMPLES - 1;

const OVERHANG_PX: f64 = 2.0;

const EDGE_FIRST: f64 = 0.06;

const EDGE_SPAN: f64 = 0.88;

const EDGE_JITTER: f64 = 0.35;

const WAIST_SHARE: f64 = 0.075;

const TIGHT_WAIST_PX: f64 = 3.0;

const EDGE_PULL: f64 = 0.16;

const LEAD: f64 = 0.42;

const TIGHT_LEAD: f64 = 0.24;

const TRAIL: f64 = 0.5;

const TIGHT_TRAIL: f64 = 0.3;

const CURL: f64 = 0.12;

const TIGHTEN_FAR_PX: f64 = 320.0;

const TIGHTEN_NEAR_PX: f64 = 40.0;

const TENSION_EASE_S: f64 = 0.32;

const PRESENCE_EASE_S: f64 = 0.2;

const SETTLED: f64 = 0.002;

const GONE: f64 = 0.01;

const PART_RADIUS_PX: f64 = 96.0;

const PART_PX: f64 = 22.0;

const THREAD_ALPHA: f32 = 0.24;

const PULSE_MS: f64 = 1300.0;

const MAX_PULSES: usize = 3;

const TAIL: f64 = 0.22;

const TAIL_STEPS: usize = 6;

const TAIL_STEP: f64 = TAIL / TAIL_STEPS as f64;

const LIGHT_ALPHA: f64 = 0.9;

const LIGHT_WIDTH_PX: f32 = 1.5;

const LIGHT_IN: f64 = 0.06;

const LIGHT_OUT: f64 = 0.72;

const STILL_PULSE_MS: f64 = 900.0;

const STILL_LIGHT_ALPHA: f64 = 0.5;

const SEED: u32 = 12;

/// How a thread runs from its edge to the knot.
struct Thread {
    /// 1 from the left, -1 from the right.
    side: f64,
    edge: f64,
    slot: f64,
    curl: f64,
}

struct Tightness {
    waist: f64,
    lead: f64,
    trail: f64,
    pull: f64,
}

struct Loom {
    target: BoxProbe,
    is_still: bool,
    room: Size<f64>,
    threads: Vec<Thread>,
    lines: Vec<[Point<f64>; SAMPLES]>,
    knot: Point<f64>,
    pointer: Point<f64>,
    has_pointer: bool,
    presence: f64,
    tension: f64,
    pulses: Vec<f64>,
}

/// From -1 to 1.
fn stray_of(random: &mut Seeded) -> f64 {
    random.next() * 2.0 - 1.0
}

fn threads_of(count: f64) -> Vec<Thread> {
    let per_side = clamp(count.round(), MIN_COUNT, MAX_COUNT) as usize;
    let gap = 1.0 / (per_side - 1) as f64;
    let mut random = Seeded::new(SEED);
    let mut threads = Vec::new();
    for side in [1.0, -1.0] {
        for rank in 0..per_side {
            let share = rank as f64 * gap;
            let strayed = share + stray_of(&mut random) * EDGE_JITTER * gap;
            let placed = clamp(strayed, 0.0, 1.0);
            threads.push(Thread {
                side,
                edge: EDGE_FIRST + placed * EDGE_SPAN,
                slot: share * 2.0 - 1.0,
                curl: 1.0 + stray_of(&mut random) * CURL,
            });
        }
    }
    threads
}

fn cubic_of(start: f64, first: f64, second: f64, end: f64, along: f64) -> f64 {
    let back = 1.0 - along;
    let from_start = back * back * back * start;
    let from_first = 3.0 * back * back * along * first;
    let from_second = 3.0 * back * along * along * second;
    let from_end = along * along * along * end;
    from_start + from_first + from_second + from_end
}

/// A step on the way to the goal, and the goal itself once it is close.
fn eased_of(current: f64, goal: f64, share: f64) -> f64 {
    let next = towards(current, goal, share);
    let is_close = (goal - next).abs() < SETTLED;
    if is_close {
        return goal;
    }
    next
}

fn ease_out_of(progress: f64) -> f64 {
    let left = 1.0 - progress;
    1.0 - left * left * left
}

/// The light comes quickly and goes slowly.
fn envelope_of(progress: f64) -> f64 {
    let rising = smoothstep(0.0, LIGHT_IN, progress);
    let fading = smoothstep(LIGHT_OUT, 1.0, progress);
    rising * (1.0 - fading)
}

fn point_at(line: &[Point<f64>; SAMPLES], place: f64) -> Point<f64> {
    let lower = place.floor() as usize;
    let upper = (lower + 1).min(LAST_SAMPLE);
    let share = place - lower as f64;
    let from = line[lower];
    let to = line[upper];
    point(towards(from.x, to.x, share), towards(from.y, to.y, share))
}

fn trace_between(
    path: &mut PathBuilder,
    pen: &Pen<'_>,
    line: &[Point<f64>; SAMPLES],
    from: f64,
    to: f64,
) {
    let start = from * LAST_SAMPLE as f64;
    let end = to * LAST_SAMPLE as f64;
    if end <= start {
        return;
    }
    let first = point_at(line, start);
    let last = point_at(line, end);
    let first_inside = start.floor() as usize + 1;
    let end_inside = end.ceil() as usize;
    path.move_to(pen.at(first.x, first.y));
    for sample in &line[first_inside..end_inside] {
        path.line_to(pen.at(sample.x, sample.y));
    }
    path.line_to(pen.at(last.x, last.y));
}

impl Loom {
    fn new(count: f64, target: BoxProbe) -> Self {
        Self {
            target,
            is_still: false,
            room: Size::default(),
            threads: threads_of(count),
            lines: Vec::new(),
            knot: Point::default(),
            pointer: Point::default(),
            has_pointer: false,
            presence: 0.0,
            tension: 0.0,
            pulses: Vec::new(),
        }
    }

    fn send_light(&mut self) {
        let is_full = self.pulses.len() >= MAX_PULSES;
        if is_full {
            self.pulses.remove(0);
        }
        self.pulses.push(now_ms());
    }

    fn pulse_ms(&self) -> f64 {
        if self.is_still {
            return STILL_PULSE_MS;
        }
        PULSE_MS
    }

    /// The knot is in the middle of the target, or of the room without one.
    fn place_knot(&mut self, pen: &Pen<'_>) {
        self.knot = point(self.room.width / 2.0, self.room.height / 2.0);
        if let Some(target) = self.target.get() {
            let center = target.center() - pen.bounds.origin;
            self.knot = point(f64::from(center.x), f64::from(center.y));
        }
    }

    fn tension_goal(&self) -> f64 {
        if !self.has_pointer {
            return 0.0;
        }
        let across = self.pointer.x - self.knot.x;
        let down = self.pointer.y - self.knot.y;
        smoothstep(TIGHTEN_FAR_PX, TIGHTEN_NEAR_PX, across.hypot(down))
    }

    /// Whether the hand is still coming or going.
    fn ease_hand(&mut self, seconds: f64) -> bool {
        let presence_goal = f64::from(u8::from(self.has_pointer));
        let tension_goal = self.tension_goal();
        let presence_share = share_of(seconds, PRESENCE_EASE_S);
        let tension_share = share_of(seconds, TENSION_EASE_S);
        self.presence = eased_of(self.presence, presence_goal, presence_share);
        self.tension = eased_of(self.tension, tension_goal, tension_share);
        let is_presence_settled = self.presence == presence_goal;
        let is_tension_settled = self.tension == tension_goal;
        let has_settled = is_presence_settled && is_tension_settled;
        !has_settled
    }

    fn tightness(&self) -> Tightness {
        let rest_waist = self.room.height * WAIST_SHARE;
        Tightness {
            waist: towards(rest_waist, TIGHT_WAIST_PX, self.tension),
            lead: towards(LEAD, TIGHT_LEAD, self.tension),
            trail: towards(TRAIL, TIGHT_TRAIL, self.tension),
            pull: self.tension * EDGE_PULL,
        }
    }

    fn line_of(&self, thread: &Thread, tightness: &Tightness) -> [Point<f64>; SAMPLES] {
        let knot = self.knot;
        let mut start_x = -OVERHANG_PX;
        if thread.side < 0.0 {
            start_x = self.room.width + OVERHANG_PX;
        }
        let rest_y = thread.edge * self.room.height;
        let start_y = towards(rest_y, knot.y, tightness.pull);
        let end_y = knot.y + thread.slot * tightness.waist;
        let span = (knot.x - start_x).abs();
        let lead = span * tightness.lead * thread.curl;
        let trail = span * tightness.trail;
        let first_x = start_x + thread.side * lead;
        let second_x = knot.x - thread.side * trail;
        std::array::from_fn(|sample| {
            let along = sample as f64 / LAST_SAMPLE as f64;
            let x = cubic_of(start_x, first_x, second_x, knot.x, along);
            let y = cubic_of(start_y, start_y, end_y, end_y, along);
            self.pushed_away(point(x, y))
        })
    }

    /// The threads make way for the pointer.
    fn pushed_away(&self, place: Point<f64>) -> Point<f64> {
        let is_away = self.presence < GONE;
        if is_away {
            return place;
        }
        let across = place.x - self.pointer.x;
        let down = place.y - self.pointer.y;
        let distance = across.hypot(down);
        let is_outside = distance >= PART_RADIUS_PX;
        let is_on_it = distance == 0.0;
        if is_outside || is_on_it {
            return place;
        }
        let nearness = 1.0 - distance / PART_RADIUS_PX;
        let looseness = 1.0 - self.tension;
        let strength = PART_PX * self.presence * looseness;
        let share = nearness * nearness * strength / distance;
        point(place.x + across * share, place.y + down * share)
    }

    fn paint_between(&self, pen: &mut Pen<'_>, from: f64, to: f64, width: Pixels, color: Hsla) {
        let mut path = PathBuilder::stroke(width);
        for line in &self.lines {
            trace_between(&mut path, pen, line, from, to);
        }
        pen.path(path, color);
    }

    fn paint_light(&self, pen: &mut Pen<'_>, sent_at: f64, now: f64) {
        let progress = clamp((now - sent_at) / self.pulse_ms(), 0.0, 1.0);
        let width = px(LIGHT_WIDTH_PX);
        if self.is_still {
            let swell = (progress * std::f64::consts::PI).sin();
            let alpha = swell * STILL_LIGHT_ALPHA;
            let color = pen.ink.opacity(alpha as f32);
            self.paint_between(pen, 0.0, 1.0, width, color);
            return;
        }
        let head = 1.0 - ease_out_of(progress);
        let strength = envelope_of(progress) * LIGHT_ALPHA;
        for step in 0..TAIL_STEPS {
            let from = head + step as f64 * TAIL_STEP;
            let to = (from + TAIL_STEP).min(1.0);
            let remaining = 1.0 - step as f64 / TAIL_STEPS as f64;
            let alpha = strength * remaining;
            let color = pen.ink.opacity(alpha as f32);
            self.paint_between(pen, from, to, width, color);
        }
    }
}

impl Scene for Loom {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        self.has_pointer = false;
        if is_still {
            self.presence = 0.0;
            self.tension = 0.0;
        }
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        let is_hand_moving = self.ease_hand(seconds);
        let lasts = self.pulse_ms();
        self.pulses.retain(|sent_at| now - sent_at < lasts);
        let has_light = !self.pulses.is_empty();
        if is_hand_moving || has_light {
            return Pace::Smooth;
        }
        Pace::Rest
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        self.place_knot(pen);
        let tightness = self.tightness();
        self.lines = self
            .threads
            .iter()
            .map(|thread| self.line_of(thread, &tightness))
            .collect();
        let line = theme().foreground.opacity(THREAD_ALPHA);
        self.paint_between(pen, 0.0, 1.0, pen.hairline(), line);
        let now = now_ms();
        for sent_at in &self.pulses {
            self.paint_light(pen, *sent_at, now);
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.pointer = at;
        self.has_pointer = true;
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
    }
}

const BETWEEN_PULSES_MS: f64 = 2600.0;

const LIGHT: &str = "light";

pub struct Background12 {
    key: Key,
}

component!(Background12);
ndekoui_gpui::default_new!(Background12);

impl Background12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target = use_box(window, cx);
        let heard = target.clone();
        let scene = use_hook(window, cx, || {
            CopyValue::new(Loom::new(DEFAULT_COUNT, heard))
        });
        let sent = use_signal(window, cx, || 0_usize);
        let light_threads = move || {
            scene.with_mut(Loom::send_light);
            sent.with_mut(|sent| *sent += 1);
        };
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let lead = PRESS_LEAD_MS as f64;
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(BETWEEN_PULSES_MS, move || press.call(LIGHT)),
                AutoplayStep::new(lead, light_threads),
            ],
            AutoplayOptions::new().loop_after(0.0),
        );
        let is_pressed = pressed.get() == Some(LIGHT);
        let hue = Look::new().text_color(default_hue());
        DemoBand::new()
            .title("Threads that gather through one button")
            .background(Stage::new(scene).is_interactive(true).look(hue))
            .probe(autoplay.probe())
            .child(
                Button::new()
                    .on_click(move |_| light_threads())
                    .look(pressed_solid_of(is_pressed))
                    .child("Light the threads")
                    .child(target.probe()),
            )
    }
}
