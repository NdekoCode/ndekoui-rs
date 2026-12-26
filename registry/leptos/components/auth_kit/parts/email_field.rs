use leptos::html::Input as InputElement;
use leptos::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn focus_on_mount(input_ref: NodeRef<InputElement>) {
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
}

#[component]
pub fn EmailField(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] error: Signal<Option<String>>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(optional)] auto_focus: bool,
    #[prop(into)] on_value_change: Callback<String>,
) -> impl IntoView {
    let input_ref = NodeRef::<InputElement>::new();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    if auto_focus {
        focus_on_mount(input_ref);
    }
    view! {
        <Field invalid=has_error class="gap-0">
            <FieldLabel class="mb-1.5">{label}</FieldLabel>
            <Input
                node_ref=input_ref
                attr:r#type="email"
                attr:inputmode="email"
                attr:autocomplete="email"
                attr:placeholder="name@company.com"
                attr:readonly=move || read_only.get()
                value=value
                on_value_change=on_value_change
            />
            <ErrorPresence error=error />
        </Field>
    }
}
