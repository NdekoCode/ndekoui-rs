use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use leptos::web_sys::{HtmlElement, ResizeObserver};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const TRAVEL_OPTIONS: &str = r#"{"duration":300,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

const ANIMATE: &str = "animate";

const CANCEL: &str = "cancel";

/// Keeps the height the frame was last drawn at. Dropping it stops
/// watching.
struct HeightWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl HeightWatch {
    fn start(frame: HtmlElement, known_height: StoredValue<Option<i32>>) -> Option<Self> {
        let watched = frame.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            let height = watched.offset_height();
            known_height.try_set_value(Some(height));
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&frame);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for HeightWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The method `name` of `target`, when it has one.
fn method_of(target: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(target, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Stops a travel that still plays.
fn cancel_travel(travel: Option<JsValue>) {
    let Some(travel) = travel else {
        return;
    };
    let Some(cancel) = method_of(&travel, CANCEL) else {
        return;
    };
    let _ = cancel.call0(&travel);
}

/// The frame's travel from `from` pixels to the height it has now, or
/// `None` when the height did not change.
fn start_travel(frame: &HtmlElement, from: i32) -> Option<JsValue> {
    let to = frame.offset_height();
    if from == to {
        return None;
    }
    let keyframes = format!(r#"[{{"height":"{from}px"}},{{"height":"{to}px"}}]"#);
    let keyframes = JSON::parse(&keyframes).ok()?;
    let options = JSON::parse(TRAVEL_OPTIONS).ok()?;
    let animate = method_of(frame, ANIMATE)?;
    animate.call2(frame, &keyframes, &options).ok()
}

/// A frame that changes height with a movement only when its key changes:
/// a fold, another view. Any other change of its content (a row that
/// arrives, a panel that opens) is followed at once, since that content
/// already moves by itself and a frame chasing it would animate the same
/// change twice. The padding leaves room for focus rings and the margin
/// takes it back.
#[component]
pub fn KeyedHeight(
    /// The frame travels to its new height when this changes, and only
    /// then.
    #[prop(into)]
    change_key: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let frame_ref = NodeRef::<Div>::new();
    let known_height = StoredValue::new(None::<i32>);
    let watch = StoredValue::new_local(None::<HeightWatch>);
    let travel = StoredValue::new_local(None::<JsValue>);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(frame) = frame_ref.get() else {
            return;
        };
        let frame: HtmlElement = frame.into();
        let started = HeightWatch::start(frame, known_height);
        watch.set_value(started);
    });
    Effect::new(move |previous: Option<()>| {
        change_key.track();
        let reduce = should_reduce_motion.get();
        let is_first = previous.is_none();
        if is_first {
            return;
        }
        let playing = travel.try_update_value(Option::take);
        cancel_travel(playing.flatten());
        if reduce {
            return;
        }
        let from = known_height.get_value();
        let Some(from) = from else {
            return;
        };
        // Runs once the page shows the new content, before the observer
        // reads its new height.
        request_animation_frame(move || {
            let Some(frame) = frame_ref.get_untracked() else {
                return;
            };
            let frame: HtmlElement = frame.into();
            let started = start_travel(&frame, from);
            travel.try_set_value(started);
        });
    });
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["-m-1 overflow-hidden", &caller_classes])
    };
    view! {
        <div node_ref=frame_ref data-slot="keyed-height" class=classes>
            <div class="p-1">{children()}</div>
        </div>
    }
}
