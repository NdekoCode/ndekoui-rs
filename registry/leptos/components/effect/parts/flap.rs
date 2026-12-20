use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Object, Reflect};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::page::{animate, cancel, set_value};

#[derive(Clone, Copy, PartialEq)]
enum HalfSide {
    Top,
    Bottom,
}

#[derive(Clone, PartialEq)]
struct Fold {
    from: String,
    to: String,
}

/// What a flap shows until its clock has a reading, so the server and the
/// browser print the same text.
pub const FLAP_PLACEHOLDER: &str = "--";

const FALL_MS: f64 = 170.0;

const LAND_MS: f64 = 170.0;

const PERSPECTIVE: &str = "perspective(14em)";

const LIT: &str = "brightness(1)";

const SHADED: &str = "brightness(0.82)";

/// The upper leaf speeds up as it falls and the lower one slows down as it
/// lands, so the card keeps one speed through the vertical.
const FALL_EASING: &str = "cubic-bezier(0.4, 0, 1, 1)";

const LAND_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// The lower leaf waits edge-on until it is its turn to land.
const WAITING_LEAF: &str = "transform:perspective(14em) rotateX(90deg)";

const HALF: &str = "absolute inset-x-0 h-1/2 overflow-hidden";

const GLYPH: &str = "absolute inset-x-0 flex h-[200%] items-center justify-center";

const CARD: &str = "hairline-ring ring-border text-foreground relative block h-[1.8em] w-[1.5em] rounded-xl leading-none font-semibold tabular-nums shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

fn plate_of(side: HalfSide) -> &'static str {
    if side == HalfSide::Top {
        return "top-0 origin-bottom rounded-t-xl bg-card";
    }
    "bottom-0 origin-top rounded-b-xl bg-muted dark:bg-background"
}

fn glyph_side_of(side: HalfSide) -> &'static str {
    if side == HalfSide::Top {
        return "top-0";
    }
    "bottom-0"
}

/// One half of a card: the figure is laid out over the whole card and this
/// window shows its upper or its lower part.
#[component]
fn Half(
    #[prop(into)] digits: Signal<String>,
    side: HalfSide,
    #[prop(optional)] node: NodeRef<Span>,
    #[prop(optional)] style: Option<&'static str>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&[HALF, plate_of(side), class]);
    let glyph_classes = cn(&[GLYPH, glyph_side_of(side)]);
    view! {
        <span node_ref=node aria-hidden="true" style=style class=classes>
            <span class=glyph_classes>{digits}</span>
        </span>
    }
}

fn keyframe_of(angle: &str, filter: &str) -> Object {
    let keyframe = Object::new();
    let transform = format!("{PERSPECTIVE} rotateX({angle})");
    let transform = JsValue::from_str(&transform);
    set_value(&keyframe, "transform", &transform);
    let filter = JsValue::from_str(filter);
    set_value(&keyframe, "filter", &filter);
    keyframe
}

fn keyframes_of(first: Object, last: Object) -> Array {
    let keyframes = Array::new();
    keyframes.push(&first);
    keyframes.push(&last);
    keyframes
}

fn options_of(duration: f64, delay: f64, easing: &str, fill: &str) -> Object {
    let options = Object::new();
    let duration = JsValue::from_f64(duration);
    set_value(&options, "duration", &duration);
    let delay = JsValue::from_f64(delay);
    set_value(&options, "delay", &delay);
    let easing = JsValue::from_str(easing);
    set_value(&options, "easing", &easing);
    let fill = JsValue::from_str(fill);
    set_value(&options, "fill", &fill);
    options
}

fn cancel_all(animations: &[JsValue]) {
    for animation in animations {
        cancel(animation);
    }
}

/// The old upper half falls forward, then the new lower half lands and
/// calls `on_done`.
fn play_fold(falling: &Element, landing: &Element, on_done: Callback<()>) -> Vec<JsValue> {
    let mut started = Vec::new();
    let fall_start = keyframe_of("0deg", LIT);
    let fall_end = keyframe_of("-90deg", SHADED);
    let fall_keyframes = keyframes_of(fall_start, fall_end);
    let fall_options = options_of(FALL_MS, 0.0, FALL_EASING, "forwards");
    let fall = animate(falling, &fall_keyframes, &fall_options);
    if let Some(fall) = fall {
        started.push(fall);
    }
    let land_start = keyframe_of("90deg", SHADED);
    let land_end = keyframe_of("0deg", LIT);
    let land_keyframes = keyframes_of(land_start, land_end);
    let land_options = options_of(LAND_MS, FALL_MS, LAND_EASING, "both");
    let land = animate(landing, &land_keyframes, &land_options);
    let Some(land) = land else {
        return started;
    };
    let finish = Closure::once_into_js(move || on_done.run(()));
    let key = JsValue::from_str("onfinish");
    let _ = Reflect::set(&land, &key, &finish);
    started.push(land);
    started
}

/// The two leaves of one fold: the old upper half falls forward, then the
/// new lower half lands. They exist only while the fold plays.
#[component]
fn Leaves(from: String, to: String, on_done: Callback<()>) -> impl IntoView {
    let falling = NodeRef::<Span>::new();
    let landing = NodeRef::<Span>::new();
    let playing = StoredValue::new_local(Vec::<JsValue>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let falling = falling.get();
        let landing = landing.get();
        let Some(falling) = falling else {
            return;
        };
        let Some(landing) = landing else {
            return;
        };
        let started = play_fold(&falling, &landing, on_done);
        playing.set_value(started);
    });
    on_cleanup(move || {
        let stopped = playing.try_update_value(std::mem::take);
        let stopped = stopped.unwrap_or_default();
        cancel_all(&stopped);
    });
    view! {
        <Half node=falling digits=from side=HalfSide::Top class="z-10" />
        <Half node=landing digits=to side=HalfSide::Bottom style=WAITING_LEAF class="z-20" />
    }
}

fn lower_digits_of(fold: Option<&Fold>, settled: String) -> String {
    let Some(fold) = fold else {
        return settled;
    };
    fold.from.clone()
}

/// A split flap card. When its figure changes the old upper half falls
/// forward over the hinge and the new lower half lands behind it, in
/// perspective. The first reading after the placeholder and any change
/// under reduced motion simply appear. Its size follows the font size of
/// its parent.
#[component]
pub fn Flap(
    /// The figure on the card, two characters wide.
    #[prop(into)]
    value: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_still = use_prefers_reduced_motion();
    let first = value.get_untracked();
    let settled = RwSignal::new(first);
    let fold = RwSignal::new(None::<Fold>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let next = value.get();
        let current = settled.get_untracked();
        let has_changed = next != current;
        if !has_changed {
            return;
        }
        let had_reading = current != FLAP_PLACEHOLDER;
        let still = is_still.get_untracked();
        let can_fold = had_reading && !still;
        settled.set(next.clone());
        if can_fold {
            let started = Fold {
                from: current,
                to: next,
            };
            fold.set(Some(started));
            return;
        }
        fold.set(None);
    });
    let finish_fold = Callback::new(move |()| fold.set(None));
    let upper_digits = Signal::derive(move || settled.get());
    let lower_digits = Signal::derive(move || {
        let shown = settled.get();
        fold.with(|fold| lower_digits_of(fold.as_ref(), shown))
    });
    let leaves = move || {
        let playing = fold.get()?;
        let shown = view! { <Leaves from=playing.from to=playing.to on_done=finish_fold /> };
        Some(shown)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CARD, &caller_classes])
    };

    view! {
        <span class=classes>
            <Half digits=upper_digits side=HalfSide::Top />
            <Half digits=lower_digits side=HalfSide::Bottom />
            {leaves}
            <span
                aria-hidden="true"
                class="bg-foreground/10 absolute inset-x-0 top-1/2 z-30 h-(--hairline) -translate-y-1/2"
            ></span>
        </span>
    }
}
