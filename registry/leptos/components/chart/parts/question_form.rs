use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

/// A field of one line and its button, with the hint an entry that gave nothing leaves under it.
#[component]
pub fn QuestionForm(
    #[prop(into)] value: Signal<String>,
    on_value_change: Callback<String>,
    on_submit: Callback<String>,
    /// What the field is for, for screen readers.
    #[prop(into)]
    label: String,
    #[prop(into)] placeholder: String,
    #[prop(into)] submit_label: String,
    #[prop(into)] is_submit_disabled: Signal<bool>,
    /// Shows the button held down, for a demonstration that presses it.
    #[prop(into)]
    is_submit_pressed: Signal<bool>,
    /// Said under the field after an entry that gave nothing: what to try next.
    #[prop(into)]
    hint: Signal<Option<String>>,
) -> impl IntoView {
    let field_id = use_id();
    let hint_id = use_id();
    let has_hint = Memo::new(move |_| hint.with(Option::is_some));
    let described_hint_id = hint_id.clone();
    let described_by = Signal::derive(move || described_by_of(has_hint.get(), &described_hint_id));
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        on_submit.run(value.get_untracked());
    };
    let button_class = Signal::derive(move || {
        let is_pressed = is_submit_pressed.get();
        pressed_solid_of(is_pressed).to_string()
    });
    let hint_line = move || {
        let text = hint.get()?;
        let id = hint_id.clone();
        let line = view! { <p id=id class="text-muted-foreground text-xs text-pretty">{text}</p> };
        Some(line)
    };
    let label_for = field_id.clone();
    view! {
        <form on:submit=submit class="flex items-center gap-2">
            <label for=label_for class="sr-only">
                {label}
            </label>
            <Input
                id=field_id
                value=value
                on_value_change=on_value_change
                attr:placeholder=placeholder
                attr:autocomplete="off"
                aria_describedby=described_by
                class="min-w-0 flex-1"
            />
            <Button r#type="submit" disabled=is_submit_disabled class=button_class>
                {submit_label}
            </Button>
        </form>
        {hint_line}
    }
}
