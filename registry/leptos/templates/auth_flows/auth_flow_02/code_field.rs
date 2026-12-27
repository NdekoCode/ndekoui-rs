use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

pub fn code_problem_of(code: &str, expected: &str) -> Option<String> {
    let is_complete = code.len() == CODE_LENGTH;
    if !is_complete {
        return Some(format!("Enter the {CODE_LENGTH} digits"));
    }
    let is_right = code == expected;
    if !is_right {
        return Some("That code does not match. Check it and try again".to_string());
    }
    None
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_first_slot(field: &HtmlElement) {
    let Ok(Some(slot)) = field.query_selector("input") else {
        return;
    };
    let Ok(slot) = slot.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = slot.focus();
}

fn slots_view() -> impl IntoView {
    let slots = (0..CODE_LENGTH).map(|index| {
        let is_separated = index == SEPARATOR_AFTER;
        view! {
            <OtpFieldInput aria_label=slot_label_of(index) class="size-9 sm:size-11" />
            {is_separated.then(|| view! { <OtpFieldSeparator /> })}
        }
    });
    slots.collect_view()
}

#[component]
pub fn CodeField(
    #[prop(default = "Six-digit code")] label: &'static str,
    value: RwSignal<String>,
    error: RwSignal<Option<String>>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into)] on_complete: Callback<()>,
) -> impl IntoView {
    let field_ref = NodeRef::<Div>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    let complete = move |next: String| {
        value.set(next);
        on_complete.run(());
    };
    Effect::new(move |_| {
        let Some(field) = field_ref.get() else {
            return;
        };
        focus_first_slot(&field);
    });
    view! {
        <div node_ref=field_ref>
            <Field invalid=has_error class="gap-0">
                <FieldLabel class="mb-1.5">{label}</FieldLabel>
                <OtpField
                    length=CODE_LENGTH
                    value=value
                    autocomplete="one-time-code"
                    read_only=read_only
                    on_value_change=change
                    on_value_complete=complete
                    class="gap-1.5 sm:gap-2"
                >
                    {slots_view()}
                </OtpField>
                <ErrorPresence error=error />
            </Field>
        </div>
    }
}
