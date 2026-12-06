use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::character_limit::js_length;
use ndekoui_leptos::use_id;

use super::parts::sliding_count::{SlidingCount, direction_of};
use crate::components::hooks::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const MAX_LENGTH: usize = 50;

const COUNTER: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 text-xs tabular-nums peer-disabled:opacity-50";

/// A headline field whose character count rolls up or down inside it.
#[component]
pub fn Input34() -> impl IntoView {
    let counter_id = use_id();
    let direction = RwSignal::new(1.0);
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: MAX_LENGTH,
        ..Default::default()
    });
    let character_count = limit.character_count;
    let change_headline = move |event: ev::Event| {
        let next_value = event_target_value(&event);
        let next_length = js_length(&next_value);
        let previous = character_count.get_untracked();
        direction.set(direction_of(previous, next_length));
        limit.handle_change(&event);
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Headline"</FieldLabel>
            <div class="relative">
                <Input
                    class="peer pe-14"
                    attr:placeholder="Say what your team ships"
                    value=limit.value
                    attr:maxlength=MAX_LENGTH
                    aria_describedby=counter_id.clone()
                    on:input=change_headline
                />
                <span class=COUNTER aria-hidden="true">
                    <span class="relative flex">
                        <SlidingCount count=character_count direction=direction class="flex" />
                    </span>
                    "/"
                    {MAX_LENGTH}
                </span>
                <span id=counter_id class="sr-only" role="status">
                    {move || character_count.get()}
                    " of "
                    {MAX_LENGTH}
                    " characters used"
                </span>
            </div>
        </Field>
    }
}
