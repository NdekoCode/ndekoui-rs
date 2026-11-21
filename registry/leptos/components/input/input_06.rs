use leptos::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;

/// An invalid field with a message that says how to fix it.
#[component]
pub fn Input06() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs" invalid=true>
            <FieldLabel>"Email"</FieldLabel>
            <Input attr:r#type="email" default_value="ada@lovelace" />
            <FieldError matching=ErrorMatch::Always>
                "This address has no domain ending. Try ada@lovelace.dev."
            </FieldError>
        </Field>
    }
}
