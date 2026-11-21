use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A native file picker with its button inside the field.
#[component]
pub fn Input30() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Attachment"</FieldLabel>
            <Input
                attr:r#type="file"
                class="text-muted-foreground file:border-foreground/12 dark:file:border-foreground/15 cursor-pointer p-0 pe-2.5 file:me-2.5 file:cursor-pointer file:border-e-(length:--hairline) file:px-2.5"
            />
        </Field>
    }
}
