//! The edits that show and hide of ndekoui's Highlighter page, as
//! `app/docs/highlighter/highlighter-toggle.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::highlighter::{Highlighter, HighlighterAction, HighlighterTone};
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn button_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the edits";
    }
    "Show the edits"
}

#[component]
pub fn HighlighterToggle() -> impl IntoView {
    let is_shown = RwSignal::new(false);
    let show = Signal::derive(move || Some(is_shown.get()));
    let label = Signal::derive(move || Some(button_label_of(is_shown.get()).to_string()));
    let toggle = move |_| is_shown.update(|current| *current = !*current);

    view! {
        <div class="flex max-w-sm flex-col items-start gap-5">
            <p class="text-foreground text-base leading-relaxed">
                "The launch moves from "
                <Highlighter
                    action=HighlighterAction::Strike
                    tone=HighlighterTone::Destructive
                    show=show
                >
                    "Thursday"
                </Highlighter> " to "
                <Highlighter action=HighlighterAction::Box show=show delay=0.3>
                    "Friday at 10:00"
                </Highlighter> ", after the pricing review."
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-pressed=move || is_shown.get().to_string()
                on_click=toggle
            >
                <WordRoll text=label />
            </Button>
        </div>
    }
}
