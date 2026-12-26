use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::seal_ring::{TOP_EM, js_round, ring_of};
use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;

const TURN_SECONDS: f64 = 60.0;

const DEFAULT_SECONDS_PER_TURN: f64 = 28.0;

const TURN_KEYFRAMES: &str = r#"[{"transform":"rotate(0deg)"},{"transform":"rotate(360deg)"}]"#;

const SEAL_CLASS: &str =
    "hairline-ring relative size-[11em] overflow-hidden rounded-full p-0 ring-current/25";

const RING_CLASS: &str = "absolute inset-0 select-none *:absolute *:top-[calc(50%-var(--r))] *:left-[calc(50%-0.5em)] *:h-(--r) *:w-[1em] *:origin-bottom *:text-center *:leading-none";

fn ring_style_of(scale: f64) -> String {
    let size = js_round(scale * 1000.0) / 1000.0;
    let top = js_round((TOP_EM / size) * 1000.0) / 1000.0;
    format!("font-size:{size}em;--r:{top}em")
}

fn rate_of(seconds_per_turn: f64) -> f64 {
    let is_finite = seconds_per_turn.is_finite();
    let is_positive = seconds_per_turn > 0.0;
    let is_usable = is_finite && is_positive;
    if !is_usable {
        return TURN_SECONDS / DEFAULT_SECONDS_PER_TURN;
    }
    TURN_SECONDS / seconds_per_turn
}

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn call_method(object: &JsValue, name: &str, argument: &JsValue) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call1(object, argument);
}

fn start_turn(element: &Element) -> Option<JsValue> {
    let keyframes = JSON::parse(TURN_KEYFRAMES).ok()?;
    let options = Object::new();
    let duration = JsValue::from_f64(TURN_SECONDS * 1000.0);
    let _ = Reflect::set(&options, &"duration".into(), &duration);
    let iterations = JsValue::from_f64(f64::INFINITY);
    let _ = Reflect::set(&options, &"iterations".into(), &iterations);
    let animate = method_of(element, "animate")?;
    let animation = animate.call2(element, &keyframes, &options).ok()?;
    call_method(&animation, "pause", &JsValue::UNDEFINED);
    Some(animation)
}

fn steer(animation: &JsValue, rate: f64, should_turn: bool) {
    let rate = JsValue::from_f64(rate);
    call_method(animation, "updatePlaybackRate", &rate);
    if should_turn {
        call_method(animation, "play", &JsValue::UNDEFINED);
        return;
    }
    call_method(animation, "pause", &JsValue::UNDEFINED);
}

#[component]
fn Seal(
    text: &'static str,
    label: &'static str,
    seconds_per_turn: Signal<f64>,
    is_turning: Signal<bool>,
) -> impl IntoView {
    let seen = use_play_while_seen::<Span>();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let ring_ref = NodeRef::<Span>::new();
    let turn = StoredValue::new_local(None::<JsValue>);
    let ring = ring_of(text);
    let is_playing = seen.is_playing;
    let should_turn = Signal::derive(move || {
        let is_shown = is_playing.get();
        let is_free = !is_hovered.get();
        let is_on = is_turning.get();
        is_shown && is_on && is_free
    });
    let rate = Signal::derive(move || rate_of(seconds_per_turn.get()));
    Effect::new(move |_| {
        let chosen_rate = rate.get();
        let turns = should_turn.get();
        let Some(target) = ring_ref.get() else {
            return;
        };
        let has_turn = turn.with_value(Option::is_some);
        if !has_turn {
            let element: Element = target.unchecked_into();
            let started = start_turn(&element);
            turn.set_value(started);
        }
        turn.with_value(|animation| {
            if let Some(animation) = animation {
                steer(animation, chosen_rate, turns);
            }
        });
    });
    on_cleanup(move || {
        turn.try_with_value(|animation| {
            if let Some(animation) = animation {
                call_method(animation, "cancel", &JsValue::UNDEFINED);
            }
        });
    });
    let aria_label = format!("{label}, {text}");
    let ring_style = ring_style_of(ring.scale);
    let letters = ring
        .letters
        .into_iter()
        .map(|letter| {
            let rotate = format!("rotate:{}deg", letter.angle);
            view! { <span style=rotate>{letter.char.to_string()}</span> }
        })
        .collect_view();
    view! {
        <span
            node_ref=seen.node_ref
            class="inline-flex shrink-0"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <Badge
                variant=BadgeVariant::Default
                attr:role="img"
                attr:aria-label=aria_label
                class=SEAL_CLASS
            >
                <span node_ref=ring_ref aria-hidden="true" style=ring_style class=RING_CLASS>
                    {letters}
                </span>
                <span aria-hidden="true" class="absolute inset-[2em] rounded-full bg-current/7" />
                <span class="relative w-[5.6em] text-center text-[1.15em] leading-tight font-semibold text-balance">
                    {label}
                </span>
            </Badge>
        </span>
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

#[component]
pub fn Badge16() -> impl IntoView {
    let pace = RwSignal::new(Pace::Calm);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(CALM_SHOWN_MS, move || pace.set(Pace::Quick)),
        AutoplayStep::new(QUICK_SHOWN_MS, move || pace.set(Pace::Calm)),
    ];
    let is_enabled = Signal::derive(move || !is_hovered.get());
    let options = AutoplayOptions::new()
        .loop_after(0.0)
        .on_reset(move || pace.set(Pace::Calm))
        .enabled(is_enabled);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let choose = Callback::new(move |value: String| pace.set(pace_of(&value)));
    let seconds_per_turn = Signal::derive(move || seconds_per_turn_of(pace.get()));
    let is_turning = Signal::derive(move || pace.get() != Pace::Paused);
    let value = Signal::derive(move || value_of(pace.get()).to_string());
    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full max-w-[22rem] flex-col items-center gap-5"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <Seal
                text="Roasted in Goma"
                label="Small batch"
                seconds_per_turn=seconds_per_turn
                is_turning=is_turning
            />
            <Segments value=value segments=paces() on_value_change=choose label="Turning pace" />
        </div>
    }
}
