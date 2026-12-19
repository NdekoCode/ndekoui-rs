use std::rc::Rc;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};

use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::motion_parts::Swap;

const CLEAR_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

/// Sends a message for each plain `/` typed outside a field, after keeping
/// the browser from typing it, until it hears back. A script listens, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FOLLOW_SLASH: &str = r#"
const typingTargets = 'input, textarea, select, [contenteditable="true"]';
const isTypingTarget = (target) => {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  return Boolean(target.closest(typingTargets));
};
const focusOnSlash = (event) => {
  if (event.key !== "/") {
    return;
  }
  const isCommand = event.metaKey || event.ctrlKey;
  if (isCommand || event.altKey) {
    return;
  }
  if (isTypingTarget(event.target)) {
    return;
  }
  event.preventDefault();
  dioxus.send(true);
};
document.addEventListener("keydown", focusOnSlash);
await dioxus.recv();
document.removeEventListener("keydown", focusOnSlash);
"#;

type MountedInput = CopyValue<Option<Rc<MountedData>>>;

/// Focuses the field, or lets go of it.
fn set_input_focus(input: MountedInput, focus: bool) {
    let node = input.cloned();
    let Some(node) = node else {
        return;
    };
    spawn(async move {
        let _ = node.set_focus(focus).await;
    });
}

/// Starts listening for `/` on the page.
fn follow_slash(mut script: CopyValue<Option<Eval>>, input: MountedInput) {
    let running = document::eval(FOLLOW_SLASH);
    script.set(Some(running));
    spawn(focus_on_slash(running, input));
}

/// Focuses the field at each `/` the script sends.
async fn focus_on_slash(mut script: Eval, input: MountedInput) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        set_input_focus(input, true);
    }
}

/// Tells the script to stop listening.
fn stop_slash(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

/// The search field; `/` anywhere on the page moves the focus to it.
#[component]
pub fn SearchField(
    value: String,
    on_change: EventHandler<String>,
    placeholder: &'static str,
    class: &'static str,
) -> Element {
    let mut input = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_slash(script, input));
    use_drop(move || stop_slash(script));
    let has_value = !value.is_empty();
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        if has_value {
            on_change.call(String::new());
            return;
        }
        set_input_focus(input, false);
    };
    let clear = move |_| {
        on_change.call(String::new());
        set_input_focus(input, true);
    };
    let classes = cn(&["relative", class]);
    rsx! {
        div { class: classes,
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
            Input {
                r#type: "search",
                value,
                on_value_change: on_change,
                onkeydown: handle_key_down,
                onmounted: move |event: MountedEvent| input.set(Some(event.data())),
                placeholder,
                aria_label: placeholder,
                class: "ps-8 pe-9",
            }
            Swap {
                swap_key: has_value.to_string(),
                class: "absolute end-1.5 top-1/2 -translate-y-1/2",
                if has_value {
                    button {
                        r#type: "button",
                        onclick: clear,
                        aria_label: "Clear search",
                        class: CLEAR_BUTTON,
                        XIcon { class: "size-3.5" }
                    }
                }
                if !has_value {
                    Kbd { class: "me-0.5", "/" }
                }
            }
        }
    }
}
