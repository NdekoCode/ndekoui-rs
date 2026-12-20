use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowUpIcon;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[6lh] min-h-8 flex-1 resize-none bg-transparent px-1.5 py-1.5 text-base leading-normal outline-none md:text-[13px]";

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// Where the person types the question, sending on Enter while the field
/// can send.
#[component]
pub fn Composer(
    draft: String,
    placeholder: &'static str,
    can_send: bool,
    is_send_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let mut is_mounted = use_signal(|| false);
    let send_class = pressed_solid_of(is_send_pressed);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_value = is_mounted().then_some(draft);
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send {
            on_send.call(());
        }
    };
    rsx! {
        div { class: SHELL,
            textarea {
                value: shown_value,
                rows: "1",
                aria_label: "Question for the researcher",
                placeholder,
                oninput: move |event| on_draft_change.call(event.value()),
                onkeydown: handle_keys,
                onmounted: move |_| is_mounted.set(true),
                class: TEXTAREA,
            }
            Button {
                r#type: "button",
                size: ButtonSize::Icon,
                aria_label: "Send the question",
                disabled: !can_send,
                onclick: move |_| on_send.call(()),
                class: send_class,
                ArrowUpIcon {}
            }
        }
    }
}
