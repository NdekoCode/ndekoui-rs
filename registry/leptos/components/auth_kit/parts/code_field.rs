use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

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

fn focus_on_mount(field_ref: NodeRef<Div>) {
    Effect::new(move |_| {
        let Some(field) = field_ref.get() else {
            return;
        };
        focus_first_slot(&field);
    });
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
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] error: Signal<Option<String>>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(optional)] auto_focus: bool,
    #[prop(into)] on_value_change: Callback<String>,
    #[prop(into)] on_value_complete: Callback<String>,
) -> impl IntoView {
    let field_ref = NodeRef::<Div>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    if auto_focus {
        focus_on_mount(field_ref);
    }
    view! {
        <div node_ref=field_ref>
            <Field invalid=has_error class="gap-0">
                <FieldLabel class="mb-1.5">{label}</FieldLabel>
                <OtpField
                    length=CODE_LENGTH
                    value=value
                    autocomplete="one-time-code"
                    read_only=read_only
                    on_value_change=on_value_change
                    on_value_complete=on_value_complete
                    class="justify-between gap-1.5 sm:gap-2"
                >
                    {slots_view()}
                </OtpField>
                <ErrorPresence error=error />
            </Field>
        </div>
    }
}
