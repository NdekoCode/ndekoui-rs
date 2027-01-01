use gpui::{Background, Bounds, Fill, Pixels, canvas};
use ndekoui_gpui::look::parent_radius;
use ndekoui_gpui::motion::CubicBezier;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::border_beam::Outline;

const MS_PER_SECOND: f64 = 1000.0;

const LINE_WIDTH: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderTrailTransition {
    pub duration: f64,
    pub ease: CubicBezier,
    pub repeat: Option<u32>,
}

const DEFAULT_TRANSITION: BorderTrailTransition = BorderTrailTransition {
    duration: 5.0,
    ease: CubicBezier::new(0.0, 0.0, 1.0, 1.0),
    repeat: None,
};

#[derive(Default)]
struct Lap {
    started_at: Option<f64>,
    is_told: bool,
}

/// Where the trail is on its lap, and whether it still runs.
fn progress_of(transition: &BorderTrailTransition, started_at: f64) -> (f32, bool) {
    let elapsed = now_ms() - started_at;
    let laps = elapsed / (transition.duration * MS_PER_SECOND);
    let last_lap = transition.repeat.map(|repeat| f64::from(repeat) + 1.0);
    let is_over = last_lap.is_some_and(|last_lap| laps >= last_lap);
    if is_over {
        return (1.0, false);
    }
    let share = transition.ease.ease(laps.rem_euclid(1.0));
    (share as f32, true)
}

/// The middle of the border, whose outer edge is the edge of the box.
fn track_of(bounds: Bounds<Pixels>, radius: Pixels) -> Outline {
    let inset = px(LINE_WIDTH / 2.0);
    Outline::new(bounds.inset(inset), radius - inset)
}

fn paint_trail(track: Outline, share: f32, size: f32, fill: Background, window: &mut Window) {
    let length = track.length();
    let visible = size.min(length);
    let start = share * length - visible / 2.0;
    let line = track.line(start, visible, px(LINE_WIDTH));
    if let Some(line) = line {
        window.paint_path(line, fill);
    }
}

pub struct BorderTrail {
    key: Key,
    look: Look,
    size: f64,
    transition: BorderTrailTransition,
    on_animation_complete: Option<Callback<()>>,
    style: Look,
}

component!(BorderTrail);
ndekoui_gpui::default_new!(BorderTrail);

impl BorderTrail {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            size: 60.0,
            transition: DEFAULT_TRANSITION,
            on_animation_complete: None,
            style: Look::new(),
        }
    }

    /// Its background is the colour of the trail.
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn transition(mut self, transition: BorderTrailTransition) -> Self {
        self.transition = transition;
        self
    }

    pub fn on_animation_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_animation_complete = Some(Callback::new(on_complete));
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = style;
        self
    }
}

fn fill_of(mut look: Look) -> Background {
    let muted = Background::from(theme().muted_foreground);
    let fill = look.style().background.take();
    let Some(Fill::Color(fill)) = fill else {
        return muted;
    };
    fill
}

impl RenderOnce for BorderTrail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let lap = use_hook(window, cx, || CopyValue::new(Lap::default()));
        let radius = parent_radius();
        let size = self.size as f32;
        let transition = self.transition;
        let on_complete = self.on_animation_complete;
        let fill = fill_of(cn([self.look, self.style]));
        let trail = canvas(
            |_, _, _| {},
            move |bounds, (), window, _cx| {
                let started_at = lap.with_mut(|lap| *lap.started_at.get_or_insert_with(now_ms));
                let (mut share, mut is_running) = progress_of(&transition, started_at);
                if is_still {
                    share = 0.0;
                    is_running = false;
                }
                paint_trail(track_of(bounds, radius), share, size, fill, window);
                let is_seen = window.content_mask().bounds.intersects(&bounds);
                if is_running && is_seen {
                    window.request_animation_frame();
                }
                let was_told = lap.peek().is_told;
                let has_finished = !is_running && !was_told;
                if !has_finished {
                    return;
                }
                lap.with_mut(|lap| lap.is_told = true);
                if let Some(on_complete) = &on_complete {
                    on_complete.call(());
                }
            },
        );
        trail.absolute().inset_0().size_full()
    }
}
