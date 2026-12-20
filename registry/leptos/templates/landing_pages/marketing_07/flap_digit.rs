use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_IN_OUT_STRONG;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Top,
    Bottom,
}

const FLIP_MS: u64 = 420;

const FACE_HIDDEN: &str = "[backface-visibility:hidden]";

/// The flap upright, before it turns.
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

/// The flap upright until it starts, then turning down over its hinge.
fn flip_look_of(has_started: bool) -> String {
    if !has_started {
        return FLIP_FROM.to_string();
    }
    let ease = EASE_IN_OUT_STRONG.css();
    format!("transform:rotateX(-180deg);transition:transform {FLIP_MS}ms {ease}")
}

/// While the flap turns, the lower half still shows the digit it leaves.
fn lower_digit_of(is_flipping: bool, previous: Option<u32>, current: u32) -> u32 {
    let Some(previous) = previous else {
        return current;
    };
    if is_flipping {
        return previous;
    }
    current
}

/// One face of a half: the digit, cut to the top or the bottom half.
#[component]
fn Face(
    #[prop(into)] digit: Signal<u32>,
    part: Part,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let classes = cn(&["bg-card absolute inset-0 overflow-hidden", &class]);
    let glyph_class = cn(&[
        "absolute inset-x-0 flex h-[200%] items-center justify-center",
        glyph_shift_of(part),
    ]);
    view! {
        <span class=classes>
            <span class=glyph_class>{move || digit.get()}</span>
        </span>
    }
}

/// A half of the card that does not move.
#[component]
fn StaticHalf(#[prop(into)] digit: Signal<u32>, part: Part) -> impl IntoView {
    let classes = cn(&[
        "absolute inset-x-0 h-1/2 overflow-hidden",
        half_place_of(part),
    ]);
    view! {
        <span class=classes>
            <Face digit=digit part=part />
        </span>
    }
}

/// The upper flap falling from `from` to `to`: the old digit on its front,
/// the new one's lower half on its back. It lands once the turn is over.
#[component]
fn Flip(from: u32, to: u32, on_land: Callback<()>) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let has_started = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        // Reading the size draws the flap upright first, so the turn has a
        // start to move from.
        let _ = element.offset_height();
        has_started.set(true);
        let landing = start_timeout(move || on_land.run(()), FLIP_MS);
        on_cleanup(move || landing.clear());
    });
    let style = move || flip_look_of(has_started.get());
    let front_class = cn(&["rounded-t-lg", FACE_HIDDEN]);
    let back_class = cn(&["[transform:rotateX(180deg)] rounded-b-lg", FACE_HIDDEN]);
    view! {
        <span node_ref=node style=style class=FLAP>
            <Face digit=from part=Part::Top class=front_class />
            <Face digit=to part=Part::Bottom class=back_class />
        </span>
    }
}

/// A split-flap digit: when `value` changes, the upper flap falls over to
/// show the new digit. Under reduced motion the digit simply changes.
#[component]
pub fn FlapDigit(#[prop(into)] value: Signal<u32>) -> impl IntoView {
    let previous = RwSignal::new(None::<u32>);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |last: Option<u32>| {
        let next = value.get();
        let Some(last) = last else {
            return next;
        };
        let has_changed = last != next;
        if has_changed {
            previous.set(Some(last));
        }
        next
    });
    let is_flipping = Signal::derive(move || {
        let has_previous = previous.with(Option::is_some);
        let is_still = should_reduce_motion.get();
        has_previous && !is_still
    });
    let lower_digit = Signal::derive(move || {
        let flipping = is_flipping.get();
        lower_digit_of(flipping, previous.get(), value.get())
    });
    let land = Callback::new(move |()| previous.set(None));
    let flip = move || {
        let flipping = is_flipping.get();
        if !flipping {
            return None;
        }
        let from = previous.get()?;
        let to = value.get();
        let flap = view! { <Flip from=from to=to on_land=land /> };
        Some(flap)
    };
    view! {
        <span class=DIGIT>
            <StaticHalf digit=value part=Part::Top />
            <StaticHalf digit=lower_digit part=Part::Bottom />
            {flip}
            <span aria-hidden="true" class="bg-border absolute inset-x-0 top-1/2 z-20 h-(--hairline)"></span>
        </span>
    }
}
