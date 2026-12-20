//! The light that sweeps across the blocks of a skeleton.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys;
use leptos::web_sys::js_sys::{Function, Object, Reflect};
use leptos::web_sys::{Element, ResizeObserver};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::loops::{method_of, play_keyframes, set_value};

const BAND_WIDTH_PX: f64 = 280.0;

const SPEED_PX_PER_MS: f64 = 0.7;

const PASS_SHARE: f64 = 0.72;

const BLOCK_BASE: &str = "relative block overflow-hidden rounded-md [--sweep-light:color-mix(in_oklab,var(--card)_85%,transparent)] dark:[--sweep-light:color-mix(in_oklab,var(--foreground)_10%,transparent)]";

const BAND: &str = "pointer-events-none absolute inset-y-0 left-0 w-[280px] bg-[linear-gradient(90deg,transparent,var(--sweep-light),transparent)]";

const RESIZE: &str = "resize";

/// Whether the blocks below a scope show the light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SweepLight {
    Sweeping,
    #[default]
    Still,
}

#[derive(Clone, Copy)]
struct SweepContext(Signal<SweepLight>);

fn tint_of(light: SweepLight) -> &'static str {
    match light {
        SweepLight::Sweeping => "bg-foreground/[0.06]",
        SweepLight::Still => "bg-foreground/[0.08]",
    }
}

fn light_of(is_sweeping: bool) -> SweepLight {
    if is_sweeping {
        return SweepLight::Sweeping;
    }
    SweepLight::Still
}

fn keyframes_of(block_left: f64, viewport_width: f64) -> String {
    let start = -BAND_WIDTH_PX - block_left;
    let end = viewport_width - block_left;
    format!(
        r#"[{{"translate":"{start}px 0","offset":0}},{{"translate":"{end}px 0","offset":{PASS_SHARE}}},{{"translate":"{end}px 0","offset":1}}]"#
    )
}

fn period_of(viewport_width: f64) -> f64 {
    let travel = viewport_width + BAND_WIDTH_PX;
    let pass_ms = travel / SPEED_PX_PER_MS;
    let period = pass_ms / PASS_SHARE;
    period.round()
}

fn cancel(animation: &JsValue) {
    let Some(method) = method_of(animation, "cancel") else {
        return;
    };
    let _ = method.call0(animation);
}

/// Starts the band's pass again from where its block now stands.
fn restart_band(band: &Element, block: &Element, playing: &RefCell<Option<JsValue>>) {
    let previous = playing.borrow_mut().take();
    if let Some(previous) = previous {
        cancel(&previous);
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let width = window.inner_width().ok();
    let width = width.and_then(|width| width.as_f64());
    let width = width.unwrap_or_default();
    let left = block.get_bounding_client_rect().left();
    let keyframes = keyframes_of(left, width);
    let options = Object::new();
    let duration = JsValue::from_f64(period_of(width));
    set_value(&options, "duration", &duration);
    let iterations = JsValue::from_f64(f64::INFINITY);
    set_value(&options, "iterations", &iterations);
    let animation = play_keyframes(band, &keyframes, &options);
    if let Some(animation) = &animation {
        let key = JsValue::from_str("startTime");
        let start = JsValue::from_f64(0.0);
        let _ = Reflect::set(animation, &key, &start);
    }
    *playing.borrow_mut() = animation;
}

/// What a band runs while it is in the page.
struct BandWatch {
    playing: Rc<RefCell<Option<JsValue>>>,
    observer: ResizeObserver,
    restart: Closure<dyn FnMut()>,
}

impl BandWatch {
    fn stop(self) {
        let playing = self.playing.borrow_mut().take();
        if let Some(playing) = playing {
            cancel(&playing);
        }
        self.observer.disconnect();
        let Some(window) = web_sys::window() else {
            return;
        };
        let callback: &Function = self.restart.as_ref().unchecked_ref();
        let _ = window.remove_event_listener_with_callback(RESIZE, callback);
    }
}

fn watch_band(band: Element) -> Option<BandWatch> {
    let block = band.parent_element()?;
    let playing = Rc::new(RefCell::new(None));
    let shared = Rc::clone(&playing);
    let watched_band = band.clone();
    let watched_block = block.clone();
    let restart = Closure::<dyn FnMut()>::new(move || {
        restart_band(&watched_band, &watched_block, &shared);
    });
    restart_band(&band, &block, &playing);
    let callback: &Function = restart.as_ref().unchecked_ref();
    let observer = ResizeObserver::new(callback).ok()?;
    observer.observe(&block);
    let window = web_sys::window()?;
    let _ = window.add_event_listener_with_callback(RESIZE, callback);
    Some(BandWatch {
        playing,
        observer,
        restart,
    })
}

/// Every band runs on the document timeline (start time 0), so all of them
/// are at the same phase, and each is shifted by the left edge of its own
/// block, so they draw one light across the page.
#[component]
fn SweepBand() -> impl IntoView {
    let band_ref = NodeRef::<Span>::new();
    let watch = StoredValue::new_local(None::<BandWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(band) = band_ref.get() else {
            return;
        };
        let band: Element = band.unchecked_into();
        let started = watch_band(band);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        let stopped = stopped.flatten();
        if let Some(stopped) = stopped {
            stopped.stop();
        }
    });
    view! { <span node_ref=band_ref aria-hidden="true" class=BAND></span> }
}

/// Lights the blocks below it while `is_active` and the reduced motion
/// setting is off.
#[component]
pub fn SweepScope(#[prop(into)] is_active: Signal<bool>, children: Children) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let light = Signal::derive(move || {
        let active = is_active.get();
        let still = should_reduce_motion.get();
        let is_sweeping = active && !still;
        light_of(is_sweeping)
    });
    provide_context(SweepContext(light));
    children()
}

/// A block of a skeleton, tinted, with the light of its scope passing over
/// it.
#[component]
pub fn SweepBlock(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let given = use_context::<SweepContext>();
    let light = given.map(|context| context.0);
    let light = light.unwrap_or_default();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let tint = tint_of(light.get());
        cn(&[BLOCK_BASE, tint, &caller_classes])
    };
    let is_sweeping = move || light.get() == SweepLight::Sweeping;
    view! {
        <span data-slot="sweep-block" aria-hidden="true" class=classes>
            <Show when=is_sweeping>
                <SweepBand />
            </Show>
        </span>
    }
}
