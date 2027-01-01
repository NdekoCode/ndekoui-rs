use gpui::{Bounds, Hitbox, HitboxBehavior, MouseMoveEvent, Pixels, Point, canvas, point, size};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::look::{Curve, hairline, parent_radius};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::border_beam::Outline;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShineTrigger {
    #[default]
    Loop,
    Hover,
}

const MS_PER_SECOND: f64 = 1000.0;

/// The band of light is this share of the box wide.
const BAND_SHARE: f32 = 0.4;

/// It goes from its own width before the box to two and a half widths after its start.
const BAND_START: f32 = -1.0;

const BAND_END: f32 = 2.5;

const BAND_DEGREES: f32 = 110.0;

struct Band {
    bounds: Bounds<Pixels>,
}

impl Band {
    fn at(area: Bounds<Pixels>, progress: f32) -> Self {
        let width = area.size.width * BAND_SHARE;
        let share = BAND_START + (BAND_END - BAND_START) * progress;
        let origin = point(area.left() + width * share, area.top());
        Self {
            bounds: Bounds::new(origin, size(width, area.size.height)),
        }
    }

    /// Brightest in the middle, gone a quarter of the way from each end.
    fn strength(&self, x: Pixels, y: Pixels) -> f32 {
        let is_outside = x < self.bounds.left() || x > self.bounds.right();
        if is_outside {
            return 0.0;
        }
        let turn = BAND_DEGREES.to_radians();
        let across = turn.sin();
        let down = -turn.cos();
        let center = self.bounds.center();
        let width = f32::from(self.bounds.size.width);
        let height = f32::from(self.bounds.size.height);
        let length = width * across.abs() + height * down.abs();
        let from_center = f32::from(x - center.x) * across + f32::from(y - center.y) * down;
        let distance = (from_center / length).abs();
        (1.0 - distance * 4.0).max(0.0)
    }
}

fn paint_ring(
    area: Bounds<Pixels>,
    radius: Pixels,
    line: Pixels,
    progress: f32,
    window: &mut Window,
) {
    let band = Band::at(area, progress);
    let inset = line / 2.0;
    let outline = Outline::new(area.inset(inset), radius - inset);
    let color = window.text_style().color;
    let strength = |place: Point<Pixels>| band.strength(place.x, place.y);
    outline.paint_lit(line, color, strength, window);
}

#[derive(Clone, Copy)]
struct Shine {
    trigger: ShineTrigger,
    sweep_ms: f64,
    rest_ms: f64,
    is_still: bool,
}

#[derive(Default)]
struct Sweep {
    started_at: Option<f64>,
    is_hovered: bool,
    is_resting: bool,
}

/// Nothing is drawn between two passes: the next one is called by a timer.
fn rest(sweep: CopyValue<Sweep>, shine: Shine, turns: Signal<u32>) {
    let is_resting = sweep.peek().is_resting;
    let started_at = sweep.peek().started_at;
    let Some(started_at) = started_at else {
        return;
    };
    if is_resting {
        return;
    }
    sweep.with_mut(|sweep| sweep.is_resting = true);
    let cycle_ms = shine.sweep_ms + shine.rest_ms;
    let passed = (now_ms() - started_at).rem_euclid(cycle_ms);
    let left = cycle_ms - passed;
    let wake = move || {
        sweep.with_mut(|sweep| sweep.is_resting = false);
        turns.with_mut(|turns| *turns += 1);
    };
    start_timeout(wake, left.ceil() as u64);
}

impl Shine {
    /// How far the light is, or nothing when it waits.
    fn progress(&self, started_at: Option<f64>) -> Option<f32> {
        if self.is_still {
            return None;
        }
        let elapsed = now_ms() - started_at?;
        let mut passed = elapsed;
        if self.trigger == ShineTrigger::Loop {
            passed = elapsed.rem_euclid(self.sweep_ms + self.rest_ms);
        }
        let is_waiting = passed >= self.sweep_ms;
        if is_waiting {
            return None;
        }
        let share = passed / self.sweep_ms;
        Some(Curve::InOutStrong.ease(share as f32))
    }
}

/// The light also starts when the pointer comes over the box.
fn follow_hover(sweep: CopyValue<Sweep>, shine: Shine, hitbox: Hitbox, window: &mut Window) {
    let is_followed = shine.trigger == ShineTrigger::Hover && !shine.is_still;
    if !is_followed {
        return;
    }
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _cx| {
        if !phase.bubble() {
            return;
        }
        let is_hovered = hitbox.is_hovered(window);
        let was_hovered = sweep.peek().is_hovered;
        let has_come = is_hovered && !was_hovered;
        let last = sweep.peek().started_at;
        let is_sweeping = shine.progress(last).is_some();
        sweep.with_mut(|sweep| sweep.is_hovered = is_hovered);
        let starts = has_come && !is_sweeping;
        if starts {
            sweep.with_mut(|sweep| sweep.started_at = Some(now_ms()));
            window.refresh();
        }
    });
}

pub struct ShineBorder {
    key: Key,
    trigger: ShineTrigger,
    duration: f64,
    interval: f64,
    width: f64,
    look: Look,
}

component!(ShineBorder);
ndekoui_gpui::default_new!(ShineBorder);

impl ShineBorder {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            trigger: ShineTrigger::default(),
            duration: 1.4,
            interval: 4.0,
            width: 1.0,
            look: Look::new(),
        }
    }

    pub fn trigger(mut self, trigger: ShineTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn interval(mut self, interval: f64) -> Self {
        self.interval = interval;
        self
    }

    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ShineBorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sweep = use_hook(window, cx, || CopyValue::new(Sweep::default()));
        let turns = use_signal(window, cx, || 0_u32);
        let shine = Shine {
            trigger: self.trigger,
            sweep_ms: self.duration * MS_PER_SECOND,
            rest_ms: self.interval * MS_PER_SECOND,
            is_still: use_prefers_reduced_motion(cx),
        };
        let is_looping = shine.trigger == ShineTrigger::Loop;
        let line = px(self.width as f32);
        let outside = hairline();
        let radius = parent_radius() + outside;
        let light = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _cx| {
                follow_hover(sweep, shine, hitbox, window);
                if is_looping {
                    sweep.with_mut(|sweep| {
                        sweep.started_at.get_or_insert_with(now_ms);
                    });
                }
                let is_seen = window.content_mask().bounds.intersects(&bounds);
                let progress = shine.progress(sweep.peek().started_at);
                if let Some(progress) = progress {
                    paint_ring(bounds, radius, line, progress, window);
                }
                let is_moving = progress.is_some();
                if !is_seen || shine.is_still {
                    return;
                }
                if is_moving {
                    window.request_animation_frame();
                } else if is_looping {
                    rest(sweep, shine, turns);
                }
            },
        );
        let frame = Look::new()
            .absolute()
            .inset(-outside)
            .text_color(theme().primary);
        div().look(cn([frame, self.look])).child(light.size_full())
    }
}
