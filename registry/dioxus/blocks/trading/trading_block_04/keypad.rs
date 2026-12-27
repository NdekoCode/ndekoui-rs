use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowLeftToLineIcon;

const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

const LONGEST: usize = 6;

const PAD: &str = "grid grid-cols-3 gap-1.5 rounded-lg outline-none";

const PAD_KEY: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex h-12 cursor-pointer items-center justify-center rounded-lg text-lg font-medium tabular-nums outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100";

fn with_digit(text: &str, digit: &str) -> String {
    if text == "0" {
        return digit.to_string();
    }
    if text.len() >= LONGEST {
        return text.to_string();
    }
    format!("{text}{digit}")
}

fn without_last(text: &str) -> String {
    let mut next = text.to_string();
    next.pop();
    if next.is_empty() {
        return "0".to_string();
    }
    next
}

fn typed_from(key: &str, text: &str) -> Option<String> {
    if key == "Backspace" {
        return Some(without_last(text));
    }
    let is_digit = key.len() == 1 && key.chars().all(|digit| digit.is_ascii_digit());
    if is_digit {
        return Some(with_digit(text, key));
    }
    None
}

#[component]
fn PadKey(digit: &'static str, value: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: PAD_KEY,
            onclick: move |_| on_change.call(with_digit(&value, digit)),
            "{digit}"
        }
    }
}

#[component]
pub fn Keypad(value: String, on_change: EventHandler<String>) -> Element {
    let typed = value.clone();
    let shortened = without_last(&value);
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(next) = typed_from(&key, &typed) else {
            return;
        };
        event.prevent_default();
        on_change.call(next);
    };
    rsx! {
        div { role: "group", "aria-label": "Number of shares", class: PAD, onkeydown: press_key,
            for digit in DIGITS {
                PadKey { key: "{digit}", digit, value: value.clone(), on_change }
            }
            button {
                r#type: "button",
                class: cn(&[PAD_KEY, "text-[13px]"]),
                onclick: move |_| on_change.call("0".to_string()),
                "Clear"
            }
            PadKey { digit: "0", value: value.clone(), on_change }
            button {
                r#type: "button",
                "aria-label": "Delete the last digit",
                class: PAD_KEY,
                onclick: move |_| on_change.call(shortened.clone()),
                ArrowLeftToLineIcon { class: "size-4" }
            }
        }
    }
}
