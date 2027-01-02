use std::ops::Range;

use ndekoui_gpui::html;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

const STEP_MS: f64 = 90.0;

const PAUSE_MS: f64 = 1400.0;

const ROLL_MS: f64 = 520.0;

const ROLL_CURVE: Curve = Curve::Bezier(0.65, 0.0, 0.35, 1.0);

const QUARTER_TURN: f32 = 90.0;

/// Half of the side of a cube, in shares of the line height.
const AXIS_LH: f32 = 0.5;

const SPACE: &str = " ";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Face {
    Front,
    Bottom,
}

/// The letters that roll, with their place in the wave. A space takes its turn without moving.
fn cubes_of(text: &str) -> (Vec<Range<usize>>, Vec<usize>) {
    let mut parts = Vec::new();
    let mut positions = Vec::new();
    for (position, part) in letter_parts(text).into_iter().enumerate() {
        let is_space = &text[part.clone()] == SPACE;
        if is_space {
            continue;
        }
        parts.push(part);
        positions.push(position);
    }
    (parts, positions)
}

fn period_of(letter_count: usize) -> f64 {
    let steps = letter_count.saturating_sub(1) as f64;
    let wave_ms = steps * STEP_MS;
    wave_ms + ROLL_MS + PAUSE_MS
}

/// How far a cube is turned, in degrees. It rolls at the end of each period.
fn angle_of(position: usize, elapsed: f64, period: f64) -> f32 {
    let since_start = elapsed - position as f64 * STEP_MS;
    if since_start < 0.0 {
        return 0.0;
    }
    let in_period = since_start % period;
    let rolling = in_period - (period - ROLL_MS);
    if rolling <= 0.0 {
        return 0.0;
    }
    let share = rolling / ROLL_MS;
    ROLL_CURVE.ease(share as f32) * QUARTER_TURN
}

fn face_move(part: LetterPart, face: Face, angle: f32) -> LetterMove {
    let mut turned = angle;
    if face == Face::Bottom {
        turned -= QUARTER_TURN;
    }
    let turned = turned.to_radians();
    let radius = f32::from(part.bounds.size.height) * AXIS_LH;
    LetterMove {
        y: -turned.sin() * radius,
        scale_y: turned.cos(),
        ..LetterMove::REST
    }
}

/// Milliseconds of the wave, at its own speed. It starts again each time the text comes into view.
#[track_caller]
fn use_wave_time(window: &mut Window, cx: &mut App, is_playing: bool, speed: f64) -> f64 {
    let kept = use_hook(window, cx, || CopyValue::new(None::<(f64, f64)>));
    if !is_playing {
        kept.set(None);
        return 0.0;
    }
    let now = now_ms();
    let (elapsed, last_at) = kept.get().unwrap_or((0.0, now));
    let elapsed = elapsed + (now - last_at) * speed;
    kept.set(Some((elapsed, now)));
    window.request_animation_frame();
    elapsed
}

struct RollingLetters {
    key: Key,
    text: &'static str,
    speed: f64,
}

component!(RollingLetters);

impl RollingLetters {
    #[track_caller]
    fn new(text: &'static str) -> Self {
        Self {
            key: Key::here(),
            text,
            speed: 1.0,
        }
    }

    fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }
}

impl RenderOnce for RollingLetters {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, speed, .. } = self;

        let seen = use_play_while_seen(window, cx);
        let elapsed = use_wave_time(window, cx, seen.is_playing, speed);
        let period = period_of(text.chars().count());
        let (parts, positions) = cubes_of(text);
        let mut angles = Vec::new();
        for position in positions {
            angles.push(angle_of(position, elapsed, period));
        }
        let is_rolling = angles.iter().any(|angle| *angle > 0.0);
        let face_of = |face: Face| {
            let angles = angles.clone();
            let draw = move |part: LetterPart| face_move(part, face, angles[part.index]);
            Letters::new(text, parts.clone(), draw)
        };
        div()
            .look(Look::new().relative())
            .child(face_of(Face::Front))
            .when(is_rolling, |cubes| {
                let bottom = div().look(Look::new().absolute().inset_0());
                cubes.child(bottom.child(face_of(Face::Bottom)))
            })
            .child(seen.probe())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pace {
    Calm,
    Quick,
}

fn speed_of(pace: Pace) -> f64 {
    match pace {
        Pace::Calm => 1.0,
        Pace::Quick => 2.4,
    }
}

fn value_of(pace: Pace) -> String {
    match pace {
        Pace::Calm => "calm".to_string(),
        Pace::Quick => "quick".to_string(),
    }
}

fn pace_of(value: &str) -> Pace {
    if value == "quick" {
        return Pace::Quick;
    }
    Pace::Calm
}

fn paces() -> Vec<Segment> {
    vec![Segment::new("calm", "Calm"), Segment::new("quick", "Quick")]
}

const CALM_SHOWN_MS: f64 = 9000.0;

const QUICK_SHOWN_MS: f64 = 6000.0;

const SMALLEST: Pixels = px(36.0);

const LARGEST: Pixels = px(64.0);

pub struct TextEffect06 {
    key: Key,
}

component!(TextEffect06);
ndekoui_gpui::default_new!(TextEffect06);

impl TextEffect06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pace = use_signal(window, cx, || Pace::Calm);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(CALM_SHOWN_MS, move || pace.set(Pace::Quick)),
                AutoplayStep::new(QUICK_SHOWN_MS, move || pace.set(Pace::Calm)),
            ],
            AutoplayOptions::new()
                .loop_after(0.0)
                .on_reset(move || pace.set(Pace::Calm))
                .enabled(!hover.is_hovered()),
        );
        let current = pace.get();
        html::tag()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .items_center()
                    .gap_5(),
            )
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                div()
                    .look(
                        Look::new()
                            .line_height(relative(1.1))
                            .font_weight(FontWeight::SEMIBOLD)
                            .using(|look, vars| {
                                let size = vars.cqw(14.0).clamp(SMALLEST, LARGEST);
                                look.text_size(size)
                            }),
                    )
                    .child(RollingLetters::new("Launch day").speed(speed_of(current))),
            )
            .child(
                Segments::new()
                    .value(value_of(current))
                    .segments(paces())
                    .on_value_change(move |value: String| pace.set(pace_of(&value)))
                    .label("Wave pace"),
            )
            .child(autoplay.probe())
    }
}
