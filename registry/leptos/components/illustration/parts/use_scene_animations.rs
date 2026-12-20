#![allow(dead_code, reason = "each scene uses only some of the helpers")]

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Object, Reflect};

const PLAY: &str = "play";
const PAUSE: &str = "pause";
const CANCEL: &str = "cancel";

/// The animations made for one content of the scene, and that content.
type Made = Option<(String, Vec<JsValue>)>;

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

fn call_each(animations: &[JsValue], name: &str) {
    for animation in animations {
        let Some(method) = method_of(animation, name) else {
            continue;
        };
        let _ = method.call0(animation);
    }
}

/// `element.animate(keyframes, options)`, both written as JSON. `forever`
/// repeats it without end, as `iterations: Infinity`, which JSON cannot
/// write. It is `None` when the page refuses them.
pub fn animate(
    element: &Element,
    keyframes: &str,
    options: &str,
    forever: bool,
) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let options: Object = options.dyn_into().ok()?;
    if forever {
        let key = JsValue::from_str("iterations");
        let iterations = JsValue::from_f64(f64::INFINITY);
        let _ = Reflect::set(&options, &key, &iterations);
    }
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

/// The elements under `root` that match `selector`, in page order.
pub fn elements_in(root: &Element, selector: &str) -> Vec<Element> {
    let Ok(found) = root.query_selector_all(selector) else {
        return Vec::new();
    };
    let mut elements = Vec::new();
    for index in 0..found.length() {
        let node = found.item(index);
        let element = node.and_then(|node| node.dyn_into::<Element>().ok());
        if let Some(element) = element {
            elements.push(element);
        }
    }
    elements
}

/// Cancels the animations made for another content than `key`.
fn drop_other(made: StoredValue<Made, LocalStorage>, key: &str) {
    let is_other = made.with_value(|made| {
        let made_key = made.as_ref().map(|(made_key, _)| made_key.as_str());
        made_key.is_some_and(|made_key| made_key != key)
    });
    if !is_other {
        return;
    }
    let dropped = made.try_update_value(Option::take);
    let dropped = dropped.flatten();
    if let Some((_, animations)) = dropped {
        call_each(&animations, CANCEL);
    }
}

/// The looping animations of a scene, made on its stage the first time it
/// plays. They pause while the scene does not play and resume where they
/// stopped, so nothing runs off screen or in a hidden tab. A new
/// `reset_key` drops them and makes them again, for a scene whose content
/// changed. Nothing is made on the server, nor before the first play.
pub fn use_scene_animations<Create>(
    stage: NodeRef<Div>,
    is_playing: Signal<bool>,
    create: Create,
    reset_key: Signal<String>,
) where
    Create: Fn(&Element) -> Vec<JsValue> + 'static,
{
    let made = StoredValue::new_local(None::<(String, Vec<JsValue>)>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let key = reset_key.get();
        let playing = is_playing.get();
        let stage = stage.get();
        drop_other(made, &key);
        let Some(stage) = stage else {
            return;
        };
        if !playing {
            return;
        }
        let is_made = made.with_value(Option::is_some);
        if !is_made {
            let created = create(&stage);
            made.set_value(Some((key, created)));
        }
        made.with_value(|made| {
            if let Some((_, animations)) = made {
                call_each(animations, PLAY);
            }
        });
        on_cleanup(move || {
            made.try_with_value(|made| {
                if let Some((_, animations)) = made {
                    call_each(animations, PAUSE);
                }
            });
        });
    });
    on_cleanup(move || {
        let dropped = made.try_update_value(Option::take);
        let dropped = dropped.flatten();
        if let Some((_, animations)) = dropped {
            call_each(&animations, CANCEL);
        }
    });
}
