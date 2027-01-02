use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::html;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum SwapDirection {
    #[default]
    Up,
    Down,
}

const HOLD_MS: u64 = 2600;

const TURN_MS: f64 = 640.0;

const QUARTER_TURN: f32 = 90.0;

/// How far behind the text the axis stands, in shares of the font size.
const AXIS_EM: f32 = 0.6;

const LEAVES_BY: f32 = 0.6;

const ARRIVES_FROM: f32 = 0.4;

/// One phrase that gives its place to another.
#[derive(Clone, Copy, Debug)]
struct Turn {
    previous: usize,
    started_at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Face {
    Shown,
    Hidden,
    Leaving(f32),
    Arriving(f32),
}

fn next_index_of(current: usize, count: usize) -> usize {
    let next = current + 1;
    next % count
}

fn face_of(position: usize, shown: usize, turn: Option<(usize, f32)>) -> Face {
    let is_shown = position == shown;
    let Some((previous, share)) = turn else {
        if is_shown {
            return Face::Shown;
        }
        return Face::Hidden;
    };
    if is_shown {
        return Face::Arriving(share);
    }
    if position == previous {
        return Face::Leaving(share);
    }
    Face::Hidden
}

/// A face of the block, seen from the front, when it is turned by `angle` degrees.
fn turned_move(part: LetterPart, angle: f32, opacity: f32) -> LetterMove {
    let angle = angle.to_radians();
    let radius = f32::from(part.font_size) * AXIS_EM;
    LetterMove {
        y: -angle.sin() * radius,
        scale_y: angle.cos(),
        opacity,
        pivot: Some(part.bounds.center()),
        ..LetterMove::REST
    }
}

fn move_of(part: LetterPart, face: Face, direction: SwapDirection) -> LetterMove {
    let mut away = QUARTER_TURN;
    if direction == SwapDirection::Down {
        away = -QUARTER_TURN;
    }
    match face {
        Face::Shown => LetterMove::REST,
        Face::Hidden => LetterMove {
            opacity: 0.0,
            ..LetterMove::REST
        },
        Face::Leaving(share) => {
            let left = 1.0 - share / LEAVES_BY;
            turned_move(part, away * share, left.max(0.0))
        }
        Face::Arriving(share) => {
            let come = (share - ARRIVES_FROM) / (1.0 - ARRIVES_FROM);
            turned_move(part, -away * (1.0 - share), come.max(0.0))
        }
    }
}

fn turn_key_of(is_turning: bool, index: usize) -> Option<usize> {
    if !is_turning {
        return None;
    }
    Some(index)
}

/// The phrase shown now. Each one holds for `HOLD_MS`, and the count starts again after a pause.
#[track_caller]
fn use_shown_phrase(window: &mut Window, cx: &mut App, count: usize, is_turning: bool) -> usize {
    let index = use_signal(window, cx, || 0_usize);
    let turn_key = use_hook(window, cx, || CopyValue::new(None::<usize>));
    let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
    let stop = move || {
        let stopped = timer.with_mut(|timer| timer.take());
        if let Some(stopped) = stopped {
            stopped.clear();
        }
    };
    use_drop(window, cx, stop);
    let current = index.get();
    let key = turn_key_of(is_turning, current);
    let has_new_key = turn_key.get() != key;
    if has_new_key {
        stop();
        turn_key.set(key);
        if key.is_some() {
            let next = move || index.set(next_index_of(current, count));
            let started = start_timeout(next, HOLD_MS);
            timer.set(Some(started));
        }
    }
    current
}

/// The phrase that leaves and how far the block is turned, while it turns.
#[track_caller]
fn use_turn(
    window: &mut Window,
    cx: &mut App,
    shown: usize,
    is_still: bool,
) -> Option<(usize, f32)> {
    let last_shown = use_hook(window, cx, || CopyValue::new(shown));
    let turn = use_hook(window, cx, || CopyValue::new(None::<Turn>));
    let previous = last_shown.get();
    let now = now_ms();
    if previous != shown {
        last_shown.set(shown);
        turn.set(Some(Turn {
            previous,
            started_at: now,
        }));
    }
    let current = turn.get()?;
    let progress = (now - current.started_at) / TURN_MS;
    let is_over = progress >= 1.0;
    if is_over || is_still {
        turn.set(None);
        return None;
    }
    window.request_animation_frame();
    let share = Curve::InOutStrong.ease(progress as f32);
    Some((current.previous, share))
}

struct PerspectiveSwap {
    key: Key,
    phrases: &'static [&'static str],
    direction: SwapDirection,
}

component!(PerspectiveSwap);

impl PerspectiveSwap {
    #[track_caller]
    fn new(phrases: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            phrases,
            direction: SwapDirection::Up,
        }
    }

    fn direction(mut self, direction: SwapDirection) -> Self {
        self.direction = direction;
        self
    }
}

impl RenderOnce for PerspectiveSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phrases, direction, ..
        } = self;

        let seen = use_play_while_seen(window, cx);
        let hover = use_hover(window, cx);
        let count = phrases.len();
        let has_several = count > 1;
        let can_turn = seen.is_playing && has_several;
        let is_turning = can_turn && !hover.is_hovered();
        let shown = use_shown_phrase(window, cx, count, is_turning);
        let turn = use_turn(window, cx, shown, seen.is_still);
        let spoken = phrases.join(", ");
        let cell = Look::new().col_start(1).row_start(1);

        html::tag()
            .look(Look::new().relative().grid().max_w_full().text_left())
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .children(phrases.iter().enumerate().map(|(position, phrase)| {
                let face = face_of(position, shown, turn);
                let whole = vec![0..phrase.len()];
                let draw = move |part: LetterPart| move_of(part, face, direction);
                div()
                    .id(position)
                    .look(cell.clone())
                    .child(Letters::new(*phrase, whole, draw))
            }))
            .child(div().look(Look::new().sr_only()).child(spoken))
            .child(seen.probe())
    }
}

const PHRASES: [&str; 3] = [
    "Plan the week together",
    "Ship before Friday",
    "Review on Monday",
];

const UP_SHOWN_MS: f64 = 10000.0;

const DOWN_SHOWN_MS: f64 = 10000.0;

fn value_of(direction: SwapDirection) -> String {
    match direction {
        SwapDirection::Up => "up".to_string(),
        SwapDirection::Down => "down".to_string(),
    }
}

fn direction_of(value: &str) -> SwapDirection {
    if value == "down" {
        return SwapDirection::Down;
    }
    SwapDirection::Up
}

fn directions() -> Vec<Segment> {
    vec![Segment::new("up", "Up"), Segment::new("down", "Down")]
}

pub struct TextEffect05 {
    key: Key,
}

component!(TextEffect05);
ndekoui_gpui::default_new!(TextEffect05);

impl TextEffect05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let direction = use_signal(window, cx, || SwapDirection::Up);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(UP_SHOWN_MS, move || direction.set(SwapDirection::Down)),
                AutoplayStep::new(DOWN_SHOWN_MS, move || direction.set(SwapDirection::Up)),
            ],
            AutoplayOptions::new()
                .loop_after(0.0)
                .on_reset(move || direction.set(SwapDirection::Up))
                .enabled(!hover.is_hovered()),
        );
        let turn_direction = direction.get();
        html::tag()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_5(),
            )
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .text_2xl()
                            .line_height(relative(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .at_container(px(448.0), |look| {
                                look.text_3xl().line_height(relative(1.25))
                            }),
                    )
                    .child(PerspectiveSwap::new(&PHRASES).direction(turn_direction)),
            )
            .child(
                Segments::new()
                    .value(value_of(turn_direction))
                    .segments(directions())
                    .on_value_change(move |value: String| direction.set(direction_of(&value)))
                    .label("Turn direction")
                    .look(Look::new().self_start()),
            )
            .child(autoplay.probe())
    }
}
