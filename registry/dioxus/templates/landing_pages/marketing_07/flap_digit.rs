use dioxus::prelude::*;
use ndekoui_dioxus::time::{Frames, wait_ms};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_IN_OUT_STRONG;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Top,
    Bottom,
}

const FLIP_MS: u64 = 420;

const FACE_HIDDEN: &str = "[backface-visibility:hidden]";

const FLIP_FROM: &str = "transform:rotateX(0deg)";

const DIGIT: &str = "hairline-ring ring-border text-foreground relative inline-block h-14 w-9 rounded-lg text-3xl font-semibold tabular-nums shadow-[0_1px_2px_rgb(0_0_0/0.05)] [perspective:360px] @sm:h-16 @sm:w-11 @sm:text-4xl";

const FLAP: &str =
    "absolute inset-x-0 top-0 z-10 h-1/2 origin-bottom [transform-style:preserve-3d]";

fn glyph_shift_of(part: Part) -> &'static str {
    if part == Part::Top {
        return "top-0";
    }
    "-top-full"
}

fn half_place_of(part: Part) -> &'static str {
    if part == Part::Top {
        return "top-0 rounded-t-lg";
    }
    "bottom-0 rounded-b-lg"
}

fn flip_look_of(has_started: bool) -> String {
    if !has_started {
        return FLIP_FROM.to_string();
    }
    let ease = EASE_IN_OUT_STRONG.css();
    format!("transform:rotateX(-180deg);transition:transform {FLIP_MS}ms {ease}")
}

fn lower_digit_of(is_flipping: bool, previous: Option<u32>, current: u32) -> u32 {
    let Some(previous) = previous else {
        return current;
    };
    if is_flipping {
        return previous;
    }
    current
}

fn flip_from_of(is_flipping: bool, previous: Option<u32>) -> Option<u32> {
    if !is_flipping {
        return None;
    }
    previous
}

async fn turn(mut has_started: Signal<bool>, on_land: EventHandler<()>) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    drop(frames);
    has_started.set(true);
    wait_ms(FLIP_MS).await;
    on_land.call(());
}

#[component]
fn Face(digit: u32, part: Part, #[props(into, default)] class: String) -> Element {
    let classes = cn(&["bg-card absolute inset-0 overflow-hidden", &class]);
    let glyph_class = cn(&[
        "absolute inset-x-0 flex h-[200%] items-center justify-center",
        glyph_shift_of(part),
    ]);
    rsx! {
        span { class: classes,
            span { class: glyph_class, "{digit}" }
        }
    }
}

#[component]
fn StaticHalf(digit: u32, part: Part) -> Element {
    let classes = cn(&[
        "absolute inset-x-0 h-1/2 overflow-hidden",
        half_place_of(part),
    ]);
    rsx! {
        span { class: classes,
            Face { digit, part }
        }
    }
}

#[component]
fn Flip(from: u32, to: u32, on_land: EventHandler<()>) -> Element {
    let has_started = use_signal(|| false);
    use_effect(move || {
        spawn(turn(has_started, on_land));
    });
    let style = flip_look_of(has_started());
    let front_class = cn(&["rounded-t-lg", FACE_HIDDEN]);
    let back_class = cn(&["[transform:rotateX(180deg)] rounded-b-lg", FACE_HIDDEN]);
    rsx! {
        span { style, class: FLAP,
            Face { digit: from, part: Part::Top, class: front_class }
            Face { digit: to, part: Part::Bottom, class: back_class }
        }
    }
}

#[component]
pub fn FlapDigit(value: u32) -> Element {
    let mut current = use_signal(|| value);
    let mut previous = use_signal(|| None::<u32>);
    let should_reduce_motion = use_prefers_reduced_motion();
    use_effect(use_reactive!(|value| {
        let shown = *current.peek();
        let has_changed = value != shown;
        if !has_changed {
            return;
        }
        previous.set(Some(shown));
        current.set(value);
    }));
    let is_still = should_reduce_motion();
    let from = previous();
    let to = current();
    let has_previous = from.is_some();
    let is_flipping = has_previous && !is_still;
    let lower_digit = lower_digit_of(is_flipping, from, to);
    let flip_from = flip_from_of(is_flipping, from);
    rsx! {
        span { class: DIGIT,
            StaticHalf { digit: to, part: Part::Top }
            StaticHalf { digit: lower_digit, part: Part::Bottom }
            if let Some(from) = flip_from {
                Flip {
                    key: "{from}-{to}",
                    from,
                    to,
                    on_land: move |_| previous.set(None),
                }
            }
            span {
                "aria-hidden": "true",
                class: "bg-border absolute inset-x-0 top-1/2 z-20 h-(--hairline)",
            }
        }
    }
}
