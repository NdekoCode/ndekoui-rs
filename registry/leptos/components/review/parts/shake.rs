//! A short sideways shake as an element appears, as motion's
//! `animate={{ x: [0, -4, 4, -2, 0] }}` over 240ms. Under reduced motion it
//! stays still. Its look at rest is motion's: `transform:none`.

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use ndekoui_leptos::use_prefers_reduced_motion;

/// The inline style of a shaking element at rest.
pub const SHAKE_REST: &str = "transform:none";

const SHAKE_PX: [i32; 5] = [0, -4, 4, -2, 0];

const SHAKE_MS: f64 = 240.0;

/// Motion eases each keyframe of a tween in and out.
const KEYFRAME_EASING: &str = "ease-in-out";

fn keyframes() -> Array {
    let frames = Array::new();
    for offset in SHAKE_PX {
        let frame = Object::new();
        let transform = format!("translateX({offset}px)");
        let _ = Reflect::set(&frame, &"transform".into(), &transform.into());
        let _ = Reflect::set(&frame, &"easing".into(), &KEYFRAME_EASING.into());
        frames.push(&frame);
    }
    frames
}

/// Plays the shake once with the Web Animations API, when the engine has
/// it.
fn play_shake(element: &Element) {
    let options = Object::new();
    let duration = JsValue::from_f64(SHAKE_MS);
    let _ = Reflect::set(&options, &"duration".into(), &duration);
    let Ok(method) = Reflect::get(element, &"animate".into()) else {
        return;
    };
    let Ok(animate) = method.dyn_into::<Function>() else {
        return;
    };
    let frames = keyframes();
    let _ = animate.call2(element, &frames, &options);
}

/// Shakes the element `node` holds once it is in the page, unless the
/// person prefers reduced motion. Remount the element to shake it again.
pub fn use_shake<E>(node: NodeRef<E>)
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |has_played: Option<bool>| {
        if has_played == Some(true) {
            return true;
        }
        let Some(target) = node.get() else {
            return false;
        };
        if should_reduce_motion.get_untracked() {
            return true;
        }
        let element: Element = target.unchecked_into();
        play_shake(&element);
        true
    });
}
