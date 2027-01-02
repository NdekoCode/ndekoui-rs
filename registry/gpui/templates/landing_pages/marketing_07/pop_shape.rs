use ndekoui_gpui::motion::{
    EASE_IN_OUT, InViewOptions, Target, Transition, use_in_view_within, use_moving_look,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Circle,
    Ring,
    Square,
    Pill,
}

const POP: Transition = Transition::spring(0.5, 0.0);

const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

fn shape_look() -> Look {
    Look::new().pointer_events_none().absolute()
}

fn kind_look_of(kind: ShapeKind) -> Look {
    match kind {
        ShapeKind::Circle => Look::new().rounded_full(),
        ShapeKind::Ring => Look::new()
            .rounded_full()
            .border_7()
            .bg(transparent_black()),
        ShapeKind::Square => Look::new().rounded(theme().radius_2xl),
        ShapeKind::Pill => Look::new().rounded_full(),
    }
}

fn paint_of(kind: ShapeKind, color: Hsla) -> Look {
    if kind == ShapeKind::Ring {
        return Look::new().border_color(color);
    }
    Look::new().bg(color)
}

fn target_of(is_seen: bool, fades: bool) -> Target {
    if is_seen {
        return Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        };
    }
    let mut hidden = Target {
        opacity: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    if !fades {
        hidden.scale = Some(0.4);
    }
    hidden
}

fn transition_of(fades: bool) -> Transition {
    if fades {
        return FADE;
    }
    POP
}

pub struct PopShape {
    key: Key,
    kind: ShapeKind,
    series: SeriesSlot,
    look: Look,
    delay: f64,
}

component!(PopShape);

#[allow(dead_code)]
impl PopShape {
    #[track_caller]
    pub fn new(kind: ShapeKind, series: SeriesSlot) -> Self {
        Self {
            key: Key::here(),
            kind,
            series,
            look: Look::new(),
            delay: 0.0,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderOnce for PopShape {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            series,
            look,
            delay,
            ..
        } = self;

        let options = InViewOptions {
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let fades = use_prefers_reduced_motion(window, cx)();
        let target = target_of(view.is_in_view(), fades);
        let transition = transition_of(fades);
        let motion = use_moving_look(window, cx, &target, &transition, delay, fades);
        let color = series_color_of(series);
        let paint = paint_of(kind, color);
        let looks = cn([shape_look(), kind_look_of(kind), look]);
        div().look(cn([paint, looks, motion])).child(view.probe())
    }
}
