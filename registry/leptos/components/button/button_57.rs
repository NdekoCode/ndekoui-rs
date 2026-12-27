use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonVariant};

const LABEL: &str = "Start a project";

// NOTE: letters of these scripts join or stack, so each one alone in its own box loses its shape.
fn is_joined_script(letter: char) -> bool {
    let code = u32::from(letter);
    let is_arabic_to_myanmar = (0x0600..=0x109F).contains(&code);
    let is_khmer_to_mongolian = (0x1780..=0x18AF).contains(&code);
    let is_arabic_form_a = (0xFB50..=0xFDFF).contains(&code);
    let is_arabic_form_b = (0xFE70..=0xFEFF).contains(&code);
    let is_from_asia = is_arabic_to_myanmar || is_khmer_to_mongolian;
    let is_arabic_form = is_arabic_form_a || is_arabic_form_b;
    is_from_asia || is_arabic_form
}

fn rolling_pieces_of(label: &str) -> Vec<String> {
    let is_joined = label.chars().any(is_joined_script);
    if is_joined {
        return vec![label.to_string()];
    }
    label.chars().map(String::from).collect()
}

const LETTER_STAGGER_MS: i32 = 12;

const ROLL: &str = "transition-[translate] duration-300 ease-(--ease-out-strong) whitespace-pre";

fn letter_delay_of(index: i32) -> String {
    let delay = index * LETTER_STAGGER_MS;
    format!("transition-delay:{delay}ms")
}

fn letter_of((index, letter): (i32, String)) -> impl IntoView + use<> {
    let class = cn(&[ROLL, "group-hover/button:-translate-y-full"]);
    let style = letter_delay_of(index);
    let class_2 = cn(&[
        ROLL,
        "absolute inset-x-0 top-full group-hover/button:-translate-y-full",
    ]);
    let style_2 = letter_delay_of(index);
    view! {
        <span class="relative flex flex-col">
            <span class=class style=style>{letter.clone()}</span>
            <span class=class_2 style=style_2>{letter}</span>
        </span>
    }
}

#[component]
pub fn Button57() -> impl IntoView {
    let pieces = rolling_pieces_of(LABEL);
    let letters = (0..).zip(pieces).map(letter_of);
    let letters = letters.collect_view();
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label=LABEL>
            <span aria-hidden="true" dir="auto" class="relative flex overflow-hidden">{letters}</span>
        </Button>
    }
}
