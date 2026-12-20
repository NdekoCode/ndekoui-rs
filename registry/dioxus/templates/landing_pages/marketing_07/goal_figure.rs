use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{EASE_IN_OUT, Transition};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::answer::parts::in_view::use_in_view;
use crate::components::core::confetti::{ConfettiOptions, confetti};
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::settle::SettleItem;

use super::data::GOAL;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

/// The figure drops once this share of it is on screen.
const SEEN_AMOUNT: f64 = 0.6;

/// How long after the drop starts the figure counts up to the goal.
const LANDING_MS: u64 = 150;

/// How long after the drop starts the confetti bursts from the figure.
const BURST_MS: u64 = 700;

const CONFETTI_COLORS: &[&str] = &[
    "var(--primary)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

const DROP: Transition = Transition::tween(0.55, EASE_OUT_STRONG);

/// Under reduced motion the figure only fades in.
const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

fn hidden_look_of(fades: bool) -> &'static str {
    if fades {
        return "opacity:0";
    }
    "opacity:0;transform:translateY(-56px) scale(1.04)"
}

fn dropped_look_of() -> String {
    let timing = DROP.css_timing();
    let fade_in = timing.transition("opacity");
    let fall = timing.transition("transform");
    format!("opacity:1;transform:none;transition:{fade_in},{fall}")
}

fn faded_look_of() -> String {
    let timing = FADE.css_timing();
    let fade_in = timing.transition("opacity");
    format!("opacity:1;transition:{fade_in}")
}

fn look_of(has_dropped: bool, fades: bool) -> String {
    if !has_dropped {
        let hidden = hidden_look_of(fades);
        return hidden.to_string();
    }
    if fades {
        return faded_look_of();
    }
    dropped_look_of()
}

/// The mark the watched element carries once it has mounted, so the
/// page's observer finds it. The server draws none, as React does.
fn watch_mark_of(is_mounted: bool, id: &str) -> Option<String> {
    if !is_mounted {
        return None;
    }
    let mark = id.to_string();
    Some(mark)
}

/// Throws the burst from the centre of the figure `origin` selects. The
/// script throws nothing when the figure is not on the page.
fn burst_from(origin: String) {
    let options = ConfettiOptions {
        particle_count: 80,
        origin: Some(origin),
        spread: 100.0,
        velocity: 34.0,
        colors: CONFETTI_COLORS,
        ..ConfettiOptions::default()
    };
    confetti(options);
}

/// Lets the page draw the figure at its start, then drops it.
async fn drop_after_paint(mut has_dropped: Signal<bool>) {
    let mut frames = Frames::start();
    // The first frame draws the figure at its start; the drop moves from
    // there.
    let _ = frames.next().await;
    let _ = frames.next().await;
    has_dropped.set(true);
}

/// The goal figure, falling from above into place once the section is on
/// screen. Each replay draws a new one, which falls again.
#[component]
fn Figure(is_in_view: bool, value: f64) -> Element {
    let has_dropped = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_in_view| {
        if !is_in_view {
            return;
        }
        spawn(drop_after_paint(has_dropped));
    }));
    let look = look_of(has_dropped(), should_reduce_motion());
    rsx! {
        p {
            class: "text-6xl font-semibold tabular-nums @2xl:text-8xl",
            style: look,
            MotionNumber { value, prefix: "$" }
        }
    }
}

/// A group goal reached: the pot's figure drops in and counts up the first
/// time it is on screen, and a button drops it again.
#[component]
pub fn GoalFigure() -> Element {
    let watch_id = use_id();
    let mut is_mounted = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_mounted.set(true));
    let selector = format!("[data-goal-watch=\"{watch_id}\"]");
    let in_view = use_in_view(selector, SEEN_AMOUNT);
    // The figure is the first child of the watched element.
    let figure_selector = format!("[data-goal-watch=\"{watch_id}\"] > p:first-child");
    // The drop plays once: the section counts as seen for good.
    let mut has_seen = use_signal(|| false);
    use_effect(move || {
        let is_shown = in_view();
        if is_shown {
            has_seen.set(true);
        }
    });
    let mut value = use_signal(|| 0.0);
    let mut round = use_signal(|| 0_u32);
    use_cleanup_effect(move || {
        // Each replay drops the figure again.
        let _ = round();
        let is_seen = has_seen();
        if !is_seen {
            return;
        }
        let landing = start_timeout(move || value.set(GOAL.figure), LANDING_MS);
        let origin = figure_selector.clone();
        let burst = start_timeout(move || burst_from(origin), BURST_MS);
        on_cleanup(move || landing.clear());
        on_cleanup(move || burst.clear());
    });
    let replay = move |_| {
        value.set(0.0);
        round += 1;
    };
    let watch_mark = watch_mark_of(is_mounted(), &watch_id);
    let has_landed = value() > 0.0;
    rsx! {
        section { class: "relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-24 @5xl:px-8",
            PopShape {
                kind: ShapeKind::Pill,
                series: SeriesSlot::Five,
                class: "top-12 left-4 h-6 w-16 -rotate-12 @3xl:top-20 @3xl:left-24 @3xl:h-8 @3xl:w-24",
            }
            PopShape {
                kind: ShapeKind::Circle,
                series: SeriesSlot::One,
                delay: 0.1,
                class: "right-6 bottom-16 size-10 @3xl:right-28 @3xl:bottom-24 @3xl:size-14",
            }
            Reveal {
                class: "mx-auto max-w-3xl",
                group_class: "flex flex-col items-center gap-6 text-center",
                SettleItem { class: "flex flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{GOAL.title}"
                    }
                    p { class: "text-muted-foreground mx-auto max-w-xl text-base text-pretty",
                        "{GOAL.description}"
                    }
                }
                SettleItem {
                    div {
                        class: "flex flex-col items-center gap-3",
                        "data-goal-watch": watch_mark,
                        Figure {
                            key: "{round}",
                            is_in_view: has_seen(),
                            value: value(),
                        }
                        p { class: "text-muted-foreground text-sm", "{GOAL.caption}" }
                        p { class: "text-muted-foreground text-xs", "{GOAL.note}" }
                        ReplayButton {
                            is_shown: has_landed,
                            on_replay: replay,
                            label: GOAL.replay,
                        }
                    }
                }
            }
        }
    }
}
