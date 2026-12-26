use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

const MARK_SLOT: &str = "__MARK__";

const TRAVEL: &str = r#"
const frame = document.querySelector(`[data-ndekoui-keyed-height="__MARK__"]`);
if (!frame) {
  return;
}
const from = frame.offsetHeight;
requestAnimationFrame(() => {
  for (const animation of frame.getAnimations()) {
    if (animation.id === "ndekoui-keyed-height") {
      animation.cancel();
    }
  }
  const to = frame.offsetHeight;
  if (from === to) {
    return;
  }
  const keyframes = [{ height: `${from}px` }, { height: `${to}px` }];
  const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
  const options = { duration: 300, easing, id: "ndekoui-keyed-height" };
  frame.animate(keyframes, options);
});
"#;

fn mark_of(has_mounted: bool, mark: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(mark.to_string())
}

fn travel_on_change(mark: &str, last: Option<&str>, key: &str, can_move: bool) {
    let Some(last) = last else {
        return;
    };
    if last == key {
        return;
    }
    if !can_move {
        return;
    }
    let script = TRAVEL.replace(MARK_SLOT, mark);
    let _ = document::eval(&script);
}

#[component]
pub fn KeyedHeight(
    #[props(into)] change_key: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let mut last_key = use_hook(|| CopyValue::new(None::<String>));
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let has_mounted = *is_mounted.peek();
    let can_move = has_mounted && !reduce;
    let last = last_key.cloned();
    travel_on_change(&mark, last.as_deref(), &change_key, can_move);
    last_key.set(Some(change_key));
    let frame_mark = mark_of(is_mounted(), &mark);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["-m-1 overflow-hidden", &caller_classes]);
    rsx! {
        div {
            "data-slot": "keyed-height",
            "data-ndekoui-keyed-height": frame_mark,
            onmounted: move |_| is_mounted.set(true),
            class: classes,
            div { class: "p-1", {children} }
        }
    }
}
