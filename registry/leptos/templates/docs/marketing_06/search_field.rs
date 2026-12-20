use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::icons::{SearchIcon, XIcon};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

const CLEAR: &str = "text-muted-foreground absolute end-1 top-1/2 size-6 -translate-y-1/2";

fn focus_field(input_ref: NodeRef<InputElement>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

/// A search field with a cross that clears it: Enter opens the first result, Escape clears the
/// search.
#[component]
pub fn SearchField(
    id: String,
    #[prop(into)] value: Signal<String>,
    label: &'static str,
    placeholder: &'static str,
    #[prop(optional)] size: ControlSize,
    on_change: Callback<String>,
    on_enter: Callback<()>,
) -> impl IntoView {
    let input_ref = NodeRef::<InputElement>::new();
    let has_query = Signal::derive(move || value.with(|value| !value.is_empty()));
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            on_enter.run(());
            return;
        }
        let is_escape = key == "Escape";
        let clears = is_escape && has_query.get_untracked();
        if clears {
            event.prevent_default();
            event.stop_propagation();
            on_change.run(String::new());
        }
    };
    // The cross leaves with the search it cleared, so its field takes the focus back.
    let clear = move |_: MouseEvent| {
        on_change.run(String::new());
        focus_field(input_ref);
    };
    view! {
        <div class="relative">
            <label for=id.clone() class="sr-only">
                {label}
            </label>
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
            <Input
                node_ref=input_ref
                id=id
                attr:r#type="search"
                size=size
                attr:autocomplete="off"
                attr:spellcheck="false"
                attr:placeholder=placeholder
                value=value
                on_value_change=on_change
                on:keydown=press_key
                class="ps-8 pe-8"
            />
            <Show when=move || has_query.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Clear the search"
                    on_click=clear
                    class=CLEAR
                >
                    <XIcon class="size-3.5" />
                </Button>
            </Show>
        </div>
    }
}
