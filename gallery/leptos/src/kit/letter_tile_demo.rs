//! The letter tile demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::letter_tile::LetterTile;

/// A lettered choice of the demo.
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

/// One choice: its letter on a tile, then its words.
fn choice_row_of(choice: Choice) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <LetterTile initial=choice.letter />
            {choice.text}
        </li>
    }
}

/// Three lettered choices.
#[component]
pub fn LetterTileDemo() -> impl IntoView {
    let rows = CHOICES.into_iter().map(choice_row_of);
    let rows = rows.collect_view();

    view! { <ul class="flex flex-col gap-2 text-[13px]">{rows}</ul> }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <LetterTileDemo /> }.into_any()
}
