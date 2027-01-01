use gpui::Role;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::seal_ring::{TOP_EM, js_round, ring_of};
use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;

const DEFAULT_SECONDS_PER_TURN: f64 = 28.0;

const FULL_TURN_DEG: f64 = 360.0;

fn seal_look() -> Look {
    Look::new()
        .using(|look, vars| look.ring(theme().hairline, vars.current().opacity(0.25)))
        .relative()
        .using(|look, vars| look.size(vars.em(11.0)))
        .overflow_hidden()
        .rounded_full()
        .p_0()
}

fn ring_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .select_none()
        .children_look(|look| {
            look.absolute()
                .using(|look, vars| {
                    look.top(relative(0.5))
                        .mt(-vars.px("r"))
                        .left(relative(0.5))
                        .ml(-vars.em(0.5))
                        .h(vars.px("r"))
                        .w(vars.em(1.0))
                })
                .origin(0.5, 1.0)
                .text_center()
                .line_height(relative(1.0))
        })
}

fn ring_style_of(scale: f64) -> Look {
    let size = js_round(scale * 1000.0) / 1000.0;
    let top = js_round((TOP_EM / size) * 1000.0) / 1000.0;
    Look::new()
        .using(move |look, vars| look.text_size(vars.em(size as f32)))
        .using(move |look, vars| look.var("r", vars.em(top as f32)))
}

fn turn_in_a_second_of(seconds_per_turn: f64) -> f64 {
    let is_usable = seconds_per_turn.is_finite() && seconds_per_turn > 0.0;
    if !is_usable {
        return FULL_TURN_DEG / DEFAULT_SECONDS_PER_TURN;
    }
    FULL_TURN_DEG / seconds_per_turn
}

/// How far the ring is turned, in degrees. A new pace goes on from there.
#[track_caller]
fn use_turn(window: &mut Window, cx: &mut App, seconds_per_turn: f64, should_turn: bool) -> f64 {
    let elapsed_ms = use_running_time(window, cx, should_turn);
    let kept = use_hook(window, cx, || CopyValue::new((elapsed_ms, 0.0)));
    let (last_ms, angle) = kept.get();
    let seconds = (elapsed_ms - last_ms) / 1000.0;
    let turned = angle + seconds * turn_in_a_second_of(seconds_per_turn);
    let turned = turned % FULL_TURN_DEG;
    kept.set((elapsed_ms, turned));
    turned
}

struct Seal {
    key: Key,
    text: &'static str,
    label: &'static str,
    seconds_per_turn: f64,
    is_turning: bool,
}

component!(Seal);

impl Seal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
            label: "",
            seconds_per_turn: 0.0,
            is_turning: false,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn seconds_per_turn(mut self, seconds_per_turn: f64) -> Self {
        self.seconds_per_turn = seconds_per_turn;
        self
    }

    pub fn is_turning(mut self, is_turning: bool) -> Self {
        self.is_turning = is_turning;
        self
    }
}

impl RenderOnce for Seal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            label,
            seconds_per_turn,
            is_turning,
            ..
        } = self;

        let seen = use_play_while_seen(window, cx);
        let hover = use_hover(window, cx);
        let is_free = !hover.is_hovered();
        let is_shown = seen.is_playing && is_turning;
        let should_turn = is_shown && is_free;
        let turn = use_turn(window, cx, seconds_per_turn, should_turn);
        let ring = ring_of(text);
        let aria_label = format!("{label}, {text}");
        let ring_style = ring_style_of(ring.scale);
        html::tag()
            .look(Look::new().flex().flex_shrink_0())
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                Badge::new()
                    .look(seal_look())
                    .variant(BadgeVariant::Default)
                    .role(Role::Image)
                    .aria_label(aria_label)
                    .child(div().look(cn([ring_style, ring_look()])).children(
                        ring.letters.into_iter().enumerate().map(|(index, letter)| {
                            let angle = letter.angle + turn;
                            div()
                                .id(index)
                                .look(Look::new().rotate(angle as f32))
                                .child(letter.char.to_string())
                        }),
                    ))
                    .child(
                        div().look(
                            Look::new()
                                .absolute()
                                .using(|look, vars| look.inset(vars.em(2.0)))
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current().opacity(0.07))),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .using(|look, vars| look.text_size(vars.em(1.15)))
                                    .using(|look, vars| look.w(vars.em(5.6)))
                                    .text_center()
                                    .line_height(relative(1.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(label),
                    ),
            )
            .child(seen.probe())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Calm,
    Quick,
    Paused,
}

fn paces() -> Vec<Segment> {
    vec![
        Segment::new("calm", "Calm"),
        Segment::new("quick", "Quick"),
        Segment::new("paused", "Paused"),
    ]
}

fn value_of(pace: Pace) -> &'static str {
    match pace {
        Pace::Calm => "calm",
        Pace::Quick => "quick",
        Pace::Paused => "paused",
    }
}

fn pace_of(value: &str) -> Pace {
    match value {
        "quick" => Pace::Quick,
        "paused" => Pace::Paused,
        _ => Pace::Calm,
    }
}

fn seconds_per_turn_of(pace: Pace) -> f64 {
    match pace {
        Pace::Quick => 9.0,
        _ => 28.0,
    }
}

const CALM_SHOWN_MS: f64 = 6000.0;

const QUICK_SHOWN_MS: f64 = 5000.0;

pub struct Badge16 {
    key: Key,
}

component!(Badge16);
ndekoui_gpui::default_new!(Badge16);

#[allow(dead_code)]
impl Badge16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pace = use_signal(window, cx, || Pace::Calm);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(CALM_SHOWN_MS, {
                    let pace = pace.clone();
                    move || pace.set(Pace::Quick)
                }),
                AutoplayStep::new(QUICK_SHOWN_MS, {
                    let pace = pace.clone();
                    move || pace.set(Pace::Calm)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(0.0)
                .on_reset({
                    let pace = pace.clone();
                    move || pace.set(Pace::Calm)
                })
                .enabled(!hover.is_hovered()),
        );
        let kept = use_kept_height(window, cx);
        let choose = {
            let pace = pace.clone();
            move |value: String| pace.set(pace_of(&value))
        };
        let shown = pace();
        let is_turning = shown != Pace::Paused;
        html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_5(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                Seal::new()
                    .text("Roasted in Goma")
                    .label("Small batch")
                    .seconds_per_turn(seconds_per_turn_of(shown))
                    .is_turning(is_turning),
            )
            .child(
                Segments::new()
                    .value(value_of(shown))
                    .segments(paces())
                    .on_value_change(choose)
                    .label("Turning pace"),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
