use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowLeftIcon;

use super::data::{CODE_LENGTH, DELETE_KEY, KEYS, typed_key_of};

const KEY: &str = "hover:bg-foreground/[0.05] active:bg-foreground/[0.09] focus-visible:ring-ring/25 flex h-12 cursor-pointer items-center justify-center rounded-full text-lg font-medium tabular-nums outline-none transition-[background-color,scale] duration-150 select-none focus-visible:ring-[3px] active:scale-[0.95] disabled:pointer-events-none disabled:opacity-40 motion-reduce:active:scale-100";

fn slot_class_of(index: usize, count: usize, has_error: bool) -> &'static str {
    if has_error {
        return "bg-destructive/10 text-destructive-ink flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150";
    }
    if index == count {
        return "bg-card hairline-ring ring-primary/60 flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150";
    }
    "bg-foreground/[0.05] flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150"
}

#[component]
pub fn CodeSlots(code: String, has_error: bool) -> Element {
    let digits: Vec<char> = code.chars().collect();
    let count = digits.len();
    rsx! {
        div { "aria-hidden": "true", class: "flex justify-center gap-2.5",
            for index in 0..CODE_LENGTH {
                span { key: "{index}", class: slot_class_of(index, count, has_error),
                    if let Some(digit) = digits.get(index) {
                        "{digit}"
                    }
                }
            }
        }
        p { aria_live: "polite", class: "sr-only", "{count} of {CODE_LENGTH} digits typed" }
    }
}

#[component]
pub fn Keypad(is_locked: bool, on_key: EventHandler<&'static str>) -> Element {
    let type_key = move |event: KeyboardEvent| {
        if is_locked {
            return;
        }
        let name = event.key().to_string();
        if let Some(key) = typed_key_of(&name) {
            on_key.call(key);
        }
    };
    rsx! {
        div {
            role: "group",
            aria_label: "Keypad",
            onkeydown: type_key,
            class: "grid grid-cols-3 gap-1",
            for name in KEYS {
                if name.is_empty() {
                    span { }
                } else if name == DELETE_KEY {
                    button {
                        key: "{name}",
                        r#type: "button",
                        aria_label: "Delete the last digit",
                        disabled: is_locked,
                        onclick: move |_| on_key.call(name),
                        class: KEY,
                        ArrowLeftIcon { class: "size-5" }
                    }
                } else {
                    button {
                        key: "{name}",
                        r#type: "button",
                        disabled: is_locked,
                        onclick: move |_| on_key.call(name),
                        class: KEY,
                        "{name}"
                    }
                }
            }
        }
    }
}
