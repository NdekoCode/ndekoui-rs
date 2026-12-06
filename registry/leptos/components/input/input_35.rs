use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::character_limit::js_length;

use super::parts::sliding_count::{SlidingCount, direction_of};
use crate::components::hooks::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

const MAX_LENGTH: usize = 8;

fn character_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "character";
    }
    "characters"
}

/// A short code field that counts down the characters left below it.
#[component]
pub fn Input35() -> impl IntoView {
    let direction = RwSignal::new(-1.0);
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: MAX_LENGTH,
        ..Default::default()
    });
    let character_count = limit.character_count;
    let characters_left = Signal::derive(move || MAX_LENGTH.saturating_sub(character_count.get()));
    let character_word = move || character_word_of(characters_left.get());
    let change_code = move |event: ev::Event| {
        let next_value = event_target_value(&event);
        let next_length = js_length(&next_value);
        let next_left = MAX_LENGTH.saturating_sub(next_length);
        let previous = characters_left.get_untracked();
        direction.set(direction_of(previous, next_left));
        limit.handle_change(&event);
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Promo code"</FieldLabel>
            <Input
                attr:placeholder="SPRING24"
                value=limit.value
                attr:maxlength=MAX_LENGTH
                on:input=change_code
            />
            <FieldDescription>
                <span class="flex items-center gap-1" aria-hidden="true">
                    <span class="relative flex tabular-nums">
                        <SlidingCount count=characters_left direction=direction class="flex" />
                    </span>
                    {character_word}
                    " left"
                </span>
                <span class="sr-only" role="status">
                    {move || characters_left.get()}
                    " "
                    {character_word}
                    " left"
                </span>
            </FieldDescription>
        </Field>
    }
}
