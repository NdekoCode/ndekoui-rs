use leptos::ev::{KeyboardEvent, MouseEvent, SubmitEvent};
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::aria_interactions::focus_without_scrolling;
use ndekoui_leptos::use_id;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

fn trimmed_of(draft: &str) -> String {
    let trimmed = draft.trim();
    trimmed.to_string()
}

/// The project's name in a field, selected and ready to type over: Save keeps the trimmed name,
/// Cancel or Escape leave it as it was.
#[component]
pub fn TitleEditor(
    title: String,
    on_save: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let draft = RwSignal::new(title);
    let input_ref = NodeRef::<InputElement>::new();
    let field_id = use_id();
    let trimmed = Memo::new(move |_| draft.with(|text| trimmed_of(text)));
    let cannot_save = Signal::derive(move || trimmed.with(String::is_empty));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        focus_without_scrolling(&input);
        input.select();
    });
    let save = move |event: SubmitEvent| {
        event.prevent_default();
        let next = trimmed.get_untracked();
        if next.is_empty() {
            return;
        }
        on_save.run(next);
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_cancel.run(());
    };
    let cancel = move |_: MouseEvent| on_cancel.run(());
    let change_draft = move |text: String| draft.set(text);
    view! {
        <form
            on:submit=save
            class="flex min-w-0 flex-1 flex-wrap items-center gap-2 transition-opacity duration-150 starting:opacity-0"
        >
            <label for=field_id.clone() class="sr-only">
                "Project name"
            </label>
            <Input
                node_ref=input_ref
                id=field_id
                size=ControlSize::Lg
                attr:autocomplete="off"
                value=draft
                on_value_change=change_draft
                on:keydown=cancel_on_escape
                class="min-w-[12rem] flex-1 font-semibold"
            />
            <div class="flex items-center gap-2">
                <Button r#type="submit" disabled=cannot_save>
                    "Save"
                </Button>
                <Button r#type="button" variant=ButtonVariant::Ghost on_click=cancel>
                    "Cancel"
                </Button>
            </div>
        </form>
    }
}
