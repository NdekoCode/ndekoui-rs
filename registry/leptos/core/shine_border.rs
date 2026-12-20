use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, PointerEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{PlayTiming, PlayedKeyframes, listen};
use ndekoui_leptos::use_prefers_reduced_motion;

/// What sends the light across the border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShineTrigger {
    /// Again and again, with a rest in between.
    #[default]
    Loop,
    /// The mouse coming over the element around it, or its keyboard focus.
    Hover,
}

const MS_PER_SECOND: f64 = 1000.0;

const SWEEP_EASE: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

const FRAME_CLASS: &str =
    "text-primary pointer-events-none absolute overflow-hidden rounded-[inherit]";

const BAND_CLASS: &str = "absolute inset-y-0 left-0 w-2/5 bg-[linear-gradient(110deg,transparent_25%,currentColor_50%,transparent_75%)]";

const SWEEP: &str = r#"[{"transform":"translateX(-100%)"},{"transform":"translateX(250%)"}]"#;

fn frame_style_of(width: f64) -> String {
    format!(
        "inset:calc(var(--hairline, 1px) * -1);padding:{width}px;mask:linear-gradient(black, black) content-box exclude, linear-gradient(black, black);-webkit-mask:linear-gradient(black, black) content-box xor, linear-gradient(black, black)"
    )
}

/// A sweep, then a rest off the border until the round is over.
fn loop_sweep(band: &Element, sweep_ms: f64, rest_ms: f64) -> Option<PlayedKeyframes> {
    let cycle_ms = sweep_ms + rest_ms;
    let sweep_share = sweep_ms / cycle_ms;
    let keyframes = format!(
        r#"[{{"transform":"translateX(-100%)","offset":0,"easing":"{SWEEP_EASE}"}},{{"transform":"translateX(250%)","offset":{sweep_share}}},{{"transform":"translateX(250%)","offset":1}}]"#
    );
    let timing = PlayTiming {
        duration_ms: cycle_ms,
        rounds: f64::INFINITY,
        easing: "linear".to_string(),
        alternates: false,
        holds: false,
    };
    PlayedKeyframes::start(band, &keyframes, &timing)
}

fn single_sweep(band: &Element, sweep_ms: f64) -> Option<PlayedKeyframes> {
    let timing = PlayTiming {
        duration_ms: sweep_ms,
        rounds: 1.0,
        easing: SWEEP_EASE.to_string(),
        alternates: false,
        holds: false,
    };
    PlayedKeyframes::start(band, SWEEP, &timing)
}

fn is_running(sweep: &Option<PlayedKeyframes>) -> bool {
    sweep.as_ref().is_some_and(PlayedKeyframes::is_running)
}

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(target) = target.dyn_into::<Element>() else {
        return false;
    };
    target.matches(":focus-visible").unwrap_or(false)
}

/// A light that sweeps across the border of the element around it, which
/// must be positioned: again and again, or when the mouse or the keyboard
/// reaches it. Under reduced motion it stays off.
#[component]
pub fn ShineBorder(
    /// What sends the light across.
    #[prop(optional)]
    trigger: ShineTrigger,
    /// One sweep, in seconds.
    #[prop(default = 1.4)]
    duration: f64,
    /// The rest between two sweeps of a loop, in seconds.
    #[prop(default = 4.0)]
    interval: f64,
    /// The border's width, in pixels.
    #[prop(default = 1.0)]
    width: f64,
    /// Classes for the light: `text-*` sets its colour.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let frame = NodeRef::<Span>::new();
    let band = NodeRef::<Span>::new();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let sweep_ms = duration * MS_PER_SECOND;
    let rest_ms = interval * MS_PER_SECOND;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_looping = trigger == ShineTrigger::Loop;
        let is_still = prefers_reduced_motion.get();
        let Some(band) = band.get() else {
            return;
        };
        if !is_looping || is_still {
            return;
        }
        let sweep = loop_sweep(&band, sweep_ms, rest_ms);
        // Owned by this run of the effect, which cancels it when it ends.
        StoredValue::new_local(sweep);
    });
    Effect::new(move |_| {
        let is_hover = trigger == ShineTrigger::Hover;
        let is_still = prefers_reduced_motion.get();
        let Some(band) = band.get() else {
            return;
        };
        let owner = frame.get().and_then(|frame| frame.parent_element());
        let Some(owner) = owner else {
            return;
        };
        if !is_hover || is_still {
            return;
        }
        let current = StoredValue::new_local(None::<PlayedKeyframes>);
        let sweep = move || {
            let is_sweeping = current.with_value(is_running);
            if is_sweeping {
                return;
            }
            let started = single_sweep(&band, sweep_ms);
            current.set_value(started);
        };
        let sweep_for_keyboard = sweep.clone();
        listen(&owner, "pointerenter", move |event: PointerEvent| {
            if event.pointer_type() == "mouse" {
                sweep();
            }
        });
        listen(&owner, "focusin", move |event: FocusEvent| {
            if is_keyboard_focus(&event) {
                sweep_for_keyboard();
            }
        });
    });
    let frame_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[FRAME_CLASS, &caller_class])
    };

    view! {
        <span node_ref=frame aria-hidden="true" style=frame_style_of(width) class=frame_class>
            <span node_ref=band style="transform:translateX(-100%)" class=BAND_CLASS></span>
        </span>
    }
}
