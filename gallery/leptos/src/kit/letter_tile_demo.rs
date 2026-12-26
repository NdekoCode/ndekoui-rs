use leptos::prelude::*;

use crate::components::ui::letter_tile::LetterTile;

#[derive(Clone, Copy)]
struct Choice {
    letter: &'static str,
    text: &'static str,
}

const CHOICES: [Choice; 3] = [
    Choice {
        letter: "A",
        text: "Ship on Friday",
    },
    Choice {
        letter: "B",
        text: "Ship after the review",
    },
    Choice {
        letter: "C",
        text: "Hold the release",
    },
];

fn choice_row_of(choice: Choice) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <LetterTile initial=choice.letter />
            {choice.text}
        </li>
    }
}

#[component]
pub fn LetterTileDemo() -> impl IntoView {
    let rows = CHOICES.into_iter().map(choice_row_of);
    let rows = rows.collect_view();

    view! { <ul class="flex flex-col gap-2 text-[13px]">{rows}</ul> }
}

pub fn render() -> AnyView {
    view! { <LetterTileDemo /> }.into_any()
}
