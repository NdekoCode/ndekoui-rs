use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, StopIcon};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[6lh] min-h-8 flex-1 resize-none bg-transparent px-1.5 py-1.5 text-base leading-normal outline-none md:text-[13px]";

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn button_key_of(is_running: bool) -> &'static str {
    if is_running {
        return "stop";
    }
    "send"
}

fn button_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Stop the run";
    }
    "Send the message"
}

/// Where the person writes to the assistant: Enter sends while the field
/// can send, and the button stops the run while it works.
#[component]
pub fn Composer(
    draft: String,
    placeholder: &'static str,
    can_send: bool,
    is_running: bool,
    is_read_only: bool,
    is_send_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_stop: EventHandler<()>,
) -> Element {
    let mut is_mounted = use_signal(|| false);
    let send_class = pressed_solid_of(is_send_pressed);
    let cannot_send = !can_send;
    let is_disabled = cannot_send && !is_running;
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
    let press = move |_: MouseEvent| {
        if is_running {
            on_stop.call(());
            return;
        }
        on_send.call(());
    };
    rsx! {
        div { class: SHELL,
            textarea {
                "data-composer-field": "true",
                value: shown_value,
                rows: "1",
                aria_label: "Message to Quenby",
                placeholder,
                disabled: is_read_only,
                oninput: move |event| on_draft_change.call(event.value()),
                onkeydown: handle_keys,
                onmounted: move |_| is_mounted.set(true),
                class: TEXTAREA,
            }
            Button {
                r#type: "button",
                size: ButtonSize::Icon,
                aria_label: button_label_of(is_running),
                disabled: is_disabled,
                onclick: press,
                class: send_class,
                Swap { swap_key: button_key_of(is_running),
                    if is_running {
                        StopIcon {}
                    } else {
                        ArrowUpIcon {}
                    }
                }
            }
        }
    }
}
