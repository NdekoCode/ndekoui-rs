use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

const FRAME: &str =
    "bg-foreground/[0.02] relative isolate overflow-hidden rounded-2xl p-5 @md:p-10";

/// How much of the frame shows before the pattern drifts.
const IN_VIEW_AMOUNT: f64 = 0.2;

/// The zigzag tile: 16 by 10, drifting one whole tile to the side, so each
/// loop ends exactly where it began.
const TILE_WIDTH: &str = "16";

const TILE_HEIGHT: &str = "10";

const ZIGZAG: &str = "M0 7.5 4 2.5 8 7.5 12 2.5 16 7.5";

const HAIRLINE: &str = "stroke-width:var(--hairline, 1px)";

/// The layer reaches one tile past the left edge, so the drift never
/// uncovers a corner.
const LAYER_STYLE: &str = "top:0;left:-16px;right:0;bottom:0";

const DRIFT_FRAMES: &str =
    r#"[{"transform":"translate(0px, 0px)"},{"transform":"translate(16px, 0px)"}]"#;

/// The time the pattern takes to drift by one tile, slow enough to read as
/// a texture.
const DRIFT_OPTIONS: &str = r#"{"duration":3200,"easing":"linear"}"#;

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const CANCEL: &str = "cancel";

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn call(object: &JsValue, name: &str) {
    let Some(method) = method_of(object, name) else {
        return;
    };
    let _ = method.call0(object);
}

/// `element.animate(frames, { duration, iterations: Infinity, easing })`.
/// It is `None` when the page refuses it.
fn drift_of(element: &Element) -> Option<JsValue> {
    let frames = JSON::parse(DRIFT_FRAMES).ok()?;
    let options = JSON::parse(DRIFT_OPTIONS).ok()?;
    let options: Object = options.dyn_into().ok()?;
    let key = JsValue::from_str("iterations");
    let forever = JsValue::from_f64(f64::INFINITY);
    let _ = Reflect::set(&options, &key, &forever);
    let animate = method_of(element, "animate")?;
    animate.call2(element, &frames, &options).ok()
}

fn method_name_of(is_drifting: bool) -> &'static str {
    if is_drifting {
        return PLAY;
    }
    PAUSE
}

fn cancel_drift(animation: StoredValue<Option<JsValue>, LocalStorage>) {
    let stopped = animation.try_update_value(Option::take);
    let Some(Some(stopped)) = stopped else {
        return;
    };
    call(&stopped, CANCEL);
}

/// One Web Animation on the transform of the layer, made once and only
/// paused or played: it runs on the compositor while the frame is on
/// screen and stays where it stopped when it leaves.
fn use_drift(layer: NodeRef<Div>, is_drifting: Signal<bool>, should_reduce_motion: Signal<bool>) {
    let animation = StoredValue::new_local(None::<JsValue>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let reduces = should_reduce_motion.get();
        let Some(element) = layer.get() else {
            return;
        };
        cancel_drift(animation);
        if reduces {
            return;
        }
        let Some(started) = drift_of(&element) else {
            return;
        };
        let drifting = is_drifting.get_untracked();
        let name = method_name_of(drifting);
        call(&started, name);
        animation.set_value(Some(started));
    });
    Effect::new(move |_| {
        let drifting = is_drifting.get();
        let name = method_name_of(drifting);
        animation.with_value(|current| {
            let Some(current) = current else {
                return;
            };
            call(current, name);
        });
    });
    on_cleanup(move || cancel_drift(animation));
}

/// A tray drawn with a pattern of hairlines around a solid panel. The
/// pattern drifts while the tray is on screen, stops off screen and in a
/// hidden tab, and stays still under reduced motion.
#[component]
pub fn PatternFrame(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let frame_ref = NodeRef::<Div>::new();
    let layer_ref = NodeRef::<Div>::new();
    let raw_id = use_id();
    let is_in_view = use_in_view(frame_ref, IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let pattern_id = format!("pattern-{raw_id}");
    let fill = format!("url(#{pattern_id})");
    let is_drifting = Signal::derive(move || {
        let in_view = is_in_view.get();
        in_view && is_visible.get()
    });
    use_drift(layer_ref, is_drifting, should_reduce_motion);
    let classes = move || {
        let given = class.get();
        let caller = given.unwrap_or_default();
        cn(&[FRAME, &caller])
    };
    view! {
        <div node_ref=frame_ref class=classes>
            <div aria-hidden="true" class="pointer-events-none absolute inset-0 -z-10">
                <div node_ref=layer_ref style=LAYER_STYLE class="absolute">
                    <svg class="text-border size-full">
                        <defs>
                            <pattern
                                id=pattern_id
                                width=TILE_WIDTH
                                height=TILE_HEIGHT
                                patternUnits="userSpaceOnUse"
                            >
                                <path
                                    d=ZIGZAG
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-linejoin="round"
                                    style=HAIRLINE
                                />
                            </pattern>
                        </defs>
                        <rect width="100%" height="100%" fill=fill />
                    </svg>
                </div>
            </div>
            {children()}
        </div>
    }
}
