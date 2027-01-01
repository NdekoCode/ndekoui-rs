use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{Bounds, Canvas, PathBuilder, Pixels, Point, canvas, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const VIEW_SIDE: f32 = 36.0;

const GROUND_STRENGTH: f32 = 0.2;

const MS_PER_SECOND: f64 = 1000.0;

/// An arc of a whole turn starts and ends at the same place, so it is drawn in parts.
const ARC_PARTS: usize = 4;

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimerRingSize {
    #[default]
    Inline,
    Around,
}

impl TimerRingSize {
    fn look(self) -> Look {
        match self {
            Self::Inline => Look::new().size_3p5(),
            Self::Around => Look::new().absolute().inset_0().size_full(),
        }
    }

    fn stroke_width(self) -> f32 {
        match self {
            Self::Inline => 5.0,
            Self::Around => 2.5,
        }
    }
}

/// The arc on its way from one share of the ring to another.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Travel {
    from: f64,
    to: f64,
    seconds: f64,
    started_at: f64,
    is_running: bool,
}

impl Travel {
    fn start(from: f64, to: f64, seconds: f64) -> Self {
        Self {
            from: from.clamp(0.0, 1.0),
            to: to.clamp(0.0, 1.0),
            seconds,
            started_at: now_ms(),
            is_running: true,
        }
    }

    /// Stops where it is, or goes on from there with the time that was left.
    fn held(self, is_running: bool) -> Self {
        let left = 1.0 - self.progress();
        let rest = Self::start(self.share(), self.to, self.seconds * left);
        Self { is_running, ..rest }
    }

    fn progress(&self) -> f64 {
        if !self.is_running {
            return 0.0;
        }
        let length = self.seconds * MS_PER_SECOND;
        let is_instant = length <= 0.0;
        if is_instant {
            return 1.0;
        }
        let elapsed = now_ms() - self.started_at;
        (elapsed / length).clamp(0.0, 1.0)
    }

    fn share(&self) -> f64 {
        let distance = self.to - self.from;
        self.from + distance * self.progress()
    }

    fn is_moving(&self) -> bool {
        let is_going_somewhere = self.from != self.to;
        let has_time_left = self.progress() < 1.0;
        self.is_running && is_going_somewhere && has_time_left
    }
}

#[track_caller]
fn use_travel(window: &mut Window, cx: &mut App, ring: &TimerRing) -> Travel {
    let share = ring.share.clamp(0.0, 1.0);
    let seconds = ring.seconds;
    let kept = use_hook(window, cx, || {
        let from = ring.from.unwrap_or(share);
        CopyValue::new(Travel::start(from, share, seconds))
    });
    let mut travel = kept.get();
    let has_new_goal = travel.to != share;
    if has_new_goal {
        travel = Travel::start(travel.share(), share, seconds);
    }
    let was_held_or_let_go = travel.is_running != ring.is_running;
    if was_held_or_let_go {
        travel = travel.held(ring.is_running);
    }
    kept.set(travel);
    travel
}

fn place_on(center: Point<Pixels>, radius: Pixels, share: f32) -> Point<Pixels> {
    let angle = share * TAU - FRAC_PI_2;
    let x = center.x + radius * angle.cos();
    let y = center.y + radius * angle.sin();
    point(x, y)
}

fn paint_arc(window: &mut Window, bounds: Bounds<Pixels>, width: f32, share: f32, color: Hsla) {
    let is_empty = share <= 0.0;
    if is_empty {
        return;
    }
    let scale = bounds.size.width / VIEW_SIDE;
    let radius = scale * ((VIEW_SIDE - width) / 2.0);
    let center = bounds.center();
    let radii = point(radius, radius);
    let mut path = PathBuilder::stroke(scale * width);
    path.move_to(place_on(center, radius, 0.0));
    for part in 1..=ARC_PARTS {
        let reached = share * part as f32 / ARC_PARTS as f32;
        let end = place_on(center, radius, reached);
        path.arc_to(radii, px(0.0), false, true, end);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn arcs(travel: Travel, width: f32) -> Canvas<()> {
    let arcs = canvas(
        |_, _, _| (),
        move |bounds, (), window, _cx| {
            let color = window.text_style().color;
            let share = travel.share() as f32;
            paint_arc(window, bounds, width, 1.0, color.opacity(GROUND_STRENGTH));
            paint_arc(window, bounds, width, share, color);
        },
    );
    arcs.size_full()
}

pub struct TimerRing {
    key: Key,
    share: f64,
    from: Option<f64>,
    seconds: f64,
    is_running: bool,
    size: TimerRingSize,
    look: Look,
}

component!(TimerRing);
ndekoui_gpui::default_new!(TimerRing);

impl TimerRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            from: None,
            seconds: 0.0,
            is_running: true,
            size: TimerRingSize::default(),
            look: Look::new(),
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn from(mut self, from: f64) -> Self {
        self.from = Some(from);
        self
    }

    pub fn seconds(mut self, seconds: f64) -> Self {
        self.seconds = seconds;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn size(mut self, size: TimerRingSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TimerRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let travel = use_travel(window, cx, &self);
        if travel.is_moving() {
            window.request_animation_frame();
        }
        let resting = Look::new().flex_shrink_0();
        let look = cn([resting, self.size.look(), self.look]);
        div()
            .look(look)
            .child(arcs(travel, self.size.stroke_width()))
    }
}
