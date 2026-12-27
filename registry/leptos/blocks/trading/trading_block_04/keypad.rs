use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowLeftToLineIcon;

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
fn PadKey(digit: &'static str, value: RwSignal<String>) -> impl IntoView {
    let press = move |_: ev::MouseEvent| {
        value.update(|value| *value = with_digit(value, digit));
    };
    view! {
        <button type="button" class=PAD_KEY on:click=press>
            {digit}
        </button>
    }
}

#[component]
pub fn Keypad(value: RwSignal<String>) -> impl IntoView {
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let next = value.with_untracked(|value| typed_from(&key, value));
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        value.set(next);
    };
    let clear = move |_: ev::MouseEvent| value.set("0".to_string());
    let delete = move |_: ev::MouseEvent| {
        value.update(|value| *value = without_last(value));
    };
    let digits = DIGITS
        .into_iter()
        .map(|digit| view! { <PadKey digit=digit value=value /> })
        .collect_view();
    view! {
        <div role="group" aria-label="Number of shares" class=PAD on:keydown=press_key>
            {digits}
            <button type="button" class=cn(&[PAD_KEY, "text-[13px]"]) on:click=clear>
                "Clear"
            </button>
            <PadKey digit="0" value=value />
            <button
                type="button"
                aria-label="Delete the last digit"
                class=PAD_KEY
                on:click=delete
            >
                <ArrowLeftToLineIcon class="size-4" />
            </button>
        </div>
    }
}
