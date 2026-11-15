use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonVariant};

const LABEL: &str = "Start a project";

const LETTER_STAGGER_MS: i32 = 12;

const ROLL: &str = "transition-[translate] duration-300 ease-(--ease-out-strong) whitespace-pre";

fn letter_delay_of(index: i32) -> String {
    let delay = index * LETTER_STAGGER_MS;
    format!("transition-delay:{delay}ms")
}

fn letter_of((index, letter): (i32, char)) -> impl IntoView + use<> {
    let class = cn(&[ROLL, "group-hover/button:-translate-y-full"]);
    let style = letter_delay_of(index);
    let class_2 = cn(&[
        ROLL,
        "absolute inset-x-0 top-full group-hover/button:-translate-y-full",
    ]);
    let style_2 = letter_delay_of(index);
    view! {
        <span class="relative flex flex-col">
            <span class=class style=style>{letter.to_string()}</span>
            <span class=class_2 style=style_2>{letter.to_string()}</span>
        </span>
    }
}

/// Each letter rolls up on hover and its copy rolls in from below, one after
/// the other.
#[component]
pub fn Button57() -> impl IntoView {
    let letters = (0..).zip(LABEL.chars()).map(letter_of);
    let letters = letters.collect_view();
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label=LABEL>
            <span aria-hidden="true" class="relative flex overflow-hidden">{letters}</span>
        </Button>
    }
}
