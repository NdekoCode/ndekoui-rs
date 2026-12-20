use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{SearchIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::SECTION;

/// The search over the questions, with a button and Escape to clear it.
#[component]
pub fn SearchField(
    #[prop(into)] query: Signal<String>,
    list_id: String,
    #[prop(into)] is_clear_pressed: Signal<bool>,
    on_type: Callback<String>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let input_id = use_id();
    let has_query = Signal::derive(move || query.with(|query| !query.is_empty()));
    let clear_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if !is_escape {
            return;
        }
        if !has_query.get_untracked() {
            return;
        }
        event.prevent_default();
        on_clear.run(());
    };
    let clear_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_clear_pressed.get());
        cn(&[
            "text-muted-foreground absolute end-1 top-1/2 -translate-y-1/2",
            pressed_look,
        ])
    });
    view! {
        <div class="relative">
            <label for=input_id.clone() class="sr-only">
                {SECTION.search_label}
            </label>
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2" />
            <Input
                id=input_id
                attr:r#type="search"
                size=ControlSize::Lg
                attr:autocomplete="off"
                attr:spellcheck="false"
                attr:placeholder=SECTION.search_placeholder
                attr:aria-controls=list_id
                value=query
                on_value_change=on_type
                on:keydown=clear_on_escape
                class="ps-9 pe-10"
            />
            <Show when=move || has_query.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Clear the search"
                    on_click=move |_| on_clear.run(())
                    class=clear_class
                >
                    <XIcon />
                </Button>
            </Show>
        </div>
    }
}
