use gpui::{
    Bounds, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, canvas, point,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, Target, Transition, use_entrance, use_moving_value, use_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// The marks are drawn in a square of this side.
const VIEW_SIDE: f32 = 24.0;

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.0, 0.0, 0.58, 1.0));

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

fn layer_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return HIDDEN;
    }
    SHOWN
}

fn layer_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: layer_start_of(should_reduce_motion),
        animate: SHOWN,
        exit: HIDDEN,
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

/// The strokes that say the work is done, drawn over the mark.
pub struct DoneLayer {
    key: Key,
    is_shown: bool,
    children: Vec<AnyElement>,
}

component!(DoneLayer);

impl DoneLayer {
    #[track_caller]
    pub fn new(is_shown: bool) -> Self {
        Self {
            key: Key::here(),
            is_shown,
            children: Vec::new(),
        }
    }
}

impl ParentElement for DoneLayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DoneLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = layer_motion_of(prefers_reduced_motion(cx));
        let presence = use_presence(window, cx, self.is_shown, motion);
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        let place = Look::new()
            .text_color(theme().success_foreground)
            .absolute()
            .inset_0()
            .size_full();
        div()
            .look(cn([place, presence.look()]))
            .children(self.children)
            .into_any_element()
    }
}

type Corner = (f32, f32);

/// A line that is drawn from its first point to its last one.
pub struct DrawnStroke {
    key: Key,
    points: Vec<Corner>,
    width: f32,
    duration: f64,
    delay: f64,
}

component!(DrawnStroke);

impl DrawnStroke {
    #[track_caller]
    pub fn new(points: Vec<Corner>, width: f32) -> Self {
        Self {
            key: Key::here(),
            points,
            width,
            duration: 0.28,
            delay: 0.0,
        }
    }

    /// In seconds.
    pub fn drawn_in(mut self, duration: f64, delay: f64) -> Self {
        self.duration = duration;
        self.delay = delay;
        self
    }
}

fn length_between(from: Corner, to: Corner) -> f32 {
    let across = to.0 - from.0;
    let down = to.1 - from.1;
    across.hypot(down)
}

fn length_of(points: &[Corner]) -> f32 {
    let mut length = 0.0;
    for pair in points.windows(2) {
        length += length_between(pair[0], pair[1]);
    }
    length
}

/// The points of the line once `share` of its length is drawn.
fn drawn_part(points: &[Corner], share: f32) -> Vec<Corner> {
    let mut left = length_of(points) * share;
    let mut drawn = points[..1].to_vec();
    for pair in points.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let length = length_between(from, to);
        if left < length {
            let along = left / length;
            let x = from.0 + (to.0 - from.0) * along;
            let y = from.1 + (to.1 - from.1) * along;
            drawn.push((x, y));
            return drawn;
        }
        drawn.push(to);
        left -= length;
    }
    drawn
}

fn paint_line(points: &[Corner], width: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let scale = bounds.size.width / VIEW_SIDE;
    let options = StrokeOptions {
        line_width: f32::from(scale * width),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    };
    let places: Vec<Point<Pixels>> = points
        .iter()
        .map(|(x, y)| bounds.origin + point(scale * *x, scale * *y))
        .collect();
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(options));
    path.add_polygon(&places, false);
    let color = window.text_style().color;
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

impl RenderOnce for DrawnStroke {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let starts_drawn = use_hook(window, cx, || should_reduce_motion);
        let has_entered = use_entrance(window, cx);
        let is_drawn = starts_drawn || has_entered.get();
        let goal = f64::from(u8::from(is_drawn));
        let transition = Transition::tween(self.duration, EASE_OUT_STRONG);
        let share = use_moving_value(window, cx, goal, &transition, self.delay);
        let paint = move |bounds, (), window: &mut Window, _: &mut App| {
            if share > 0.0 {
                let points = drawn_part(&self.points, share as f32);
                paint_line(&points, self.width, bounds, window);
            }
        };
        canvas(|_, _, _| {}, paint).absolute().inset_0().size_full()
    }
}
