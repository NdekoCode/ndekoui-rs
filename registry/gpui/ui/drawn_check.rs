#![allow(
    dead_code,
    reason = "a project uses only some of the tones, entrances and paces"
)]

use gpui::{Bounds, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Role, StrokeOptions};
use gpui::{canvas, point};
use ndekoui_gpui::motion::{
    CubicBezier, InViewOptions, Target, Transition, use_entrance, use_in_view_within,
    use_moving_look, use_moving_value, use_prefers_reduced_motion,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const POP: Transition = Transition::tween(0.16, EASE_OUT_STRONG);

const POP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.7),
    ..Target::NONE
};

const POP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

/// The three points of the check, in a drawing 12 wide.
const CORNERS: [(f32, f32); 3] = [(2.6, 6.4), (4.9, 8.7), (9.5, 3.6)];

const VIEW_SIDE: f32 = 12.0;

const STROKE_WIDTH: f32 = 1.9;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckTone {
    #[default]
    Primary,
    Success,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckEntrance {
    #[default]
    Pop,
    Draw,
    DrawInView,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawnCheckPace {
    #[default]
    Quick,
    Calm,
}

fn color_of(tone: DrawnCheckTone) -> Hsla {
    match tone {
        DrawnCheckTone::Primary => theme().primary,
        DrawnCheckTone::Success => theme().success,
    }
}

/// The length and the delay of the stroke, in seconds.
const fn draw_of(pace: DrawnCheckPace) -> (f64, f64) {
    match pace {
        DrawnCheckPace::Quick => (0.28, 0.08),
        DrawnCheckPace::Calm => (0.32, 0.1),
    }
}

fn chip(tone: DrawnCheckTone) -> Look {
    Look::new()
        .chip_3d(color_of(tone))
        .flex()
        .size(px(18.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
}

fn length_between(from: (f32, f32), to: (f32, f32)) -> f32 {
    let across = to.0 - from.0;
    let down = to.1 - from.1;
    across.hypot(down)
}

fn point_between(from: (f32, f32), to: (f32, f32), share: f32) -> (f32, f32) {
    let across = to.0 - from.0;
    let down = to.1 - from.1;
    (from.0 + across * share, from.1 + down * share)
}

/// The points of the check once `share` of its length is drawn.
fn drawn_points(share: f32) -> Vec<(f32, f32)> {
    let [start, corner, end] = CORNERS;
    let first_length = length_between(start, corner);
    let second_length = length_between(corner, end);
    let drawn = (first_length + second_length) * share;
    let is_past_corner = drawn > first_length;
    if is_past_corner {
        let second_share = (drawn - first_length) / second_length;
        return vec![start, corner, point_between(corner, end, second_share)];
    }
    vec![start, point_between(start, corner, drawn / first_length)]
}

fn paint_check(share: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let is_unseen = share <= 0.0;
    if is_unseen {
        return;
    }
    let scale = bounds.size.width / VIEW_SIDE;
    let options = StrokeOptions {
        line_width: f32::from(scale * STROKE_WIDTH),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    };
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(options));
    for (index, (x, y)) in drawn_points(share).into_iter().enumerate() {
        let place = bounds.origin + point(scale * x, scale * y);
        if index == 0 {
            path.move_to(place);
        } else {
            path.line_to(place);
        }
    }
    let color = window.text_style().color;
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

struct Stroke {
    key: Key,
    pace: DrawnCheckPace,
    is_cued: bool,
    starts_drawn: bool,
}

component!(Stroke);

impl RenderOnce for Stroke {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (duration, delay) = draw_of(self.pace);
        let transition = Transition::tween(duration, EASE_OUT_STRONG);
        let has_entered = use_entrance(window, cx);
        let is_started = self.is_cued && has_entered.get();
        let is_drawn = self.starts_drawn || is_started;
        let goal = f64::from(u8::from(is_drawn));
        let share = use_moving_value(window, cx, goal, &transition, delay);
        let paint = move |bounds, (), window: &mut Window, _: &mut App| {
            paint_check(share as f32, bounds, window);
        };
        canvas(|_, _, _| {}, paint).size_3().flex_shrink_0()
    }
}

pub struct DrawnCheck {
    key: Key,
    tone: DrawnCheckTone,
    label: Option<SharedString>,
    entrance: DrawnCheckEntrance,
    pace: DrawnCheckPace,
    look: Look,
    starts_at_rest: bool,
}

component!(DrawnCheck);
ndekoui_gpui::default_new!(DrawnCheck);

impl DrawnCheck {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tone: DrawnCheckTone::default(),
            label: None,
            entrance: DrawnCheckEntrance::default(),
            pace: DrawnCheckPace::default(),
            look: Look::new(),
            starts_at_rest: false,
        }
    }

    pub fn tone(mut self, tone: DrawnCheckTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn entrance(mut self, entrance: DrawnCheckEntrance) -> Self {
        self.entrance = entrance;
        self
    }

    pub fn pace(mut self, pace: DrawnCheckPace) -> Self {
        self.pace = pace;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn starts_at_rest(mut self, starts_at_rest: bool) -> Self {
        self.starts_at_rest = starts_at_rest;
        self
    }
}

impl RenderOnce for DrawnCheck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduces_now = use_prefers_reduced_motion(cx);
        let fades = use_hook(window, cx, || reduces_now);
        let view_options = InViewOptions {
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let has_entered = use_entrance(window, cx);
        let pops = self.entrance == DrawnCheckEntrance::Pop;
        let is_waiting = pops && !self.starts_at_rest && !has_entered.get();
        let mut target = POP_SHOWN;
        if is_waiting {
            target = POP_HIDDEN;
        }
        if fades {
            target.scale = None;
        }
        let pop = use_moving_look(window, cx, &target, &POP, 0.0, false);
        let waits_for_view = self.entrance == DrawnCheckEntrance::DrawInView;
        let stroke = Stroke {
            key: Key::here(),
            pace: self.pace,
            is_cued: !waits_for_view || view.is_in_view(),
            starts_drawn: fades || self.starts_at_rest,
        };
        let label = self.label.filter(|label| !label.is_empty());
        div()
            .id("drawn-check")
            .look(cn([chip(self.tone), self.look, pop]))
            .when_some(label, |check, label| {
                check.role(Role::Image).aria_label(label)
            })
            .child(stroke)
            .child(view.probe())
    }
}
