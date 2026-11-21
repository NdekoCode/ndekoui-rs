use leptos::prelude::*;
use ndekoui_leptos::icons::MailIcon;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A mail icon at the end of an email field.
#[component]
pub fn Input10() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Email"</FieldLabel>
            <div class="relative">
                <Input class="peer pe-8" attr:r#type="email" attr:placeholder="you@example.com" />
                <span
                    class="text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex w-8 items-center justify-center peer-disabled:opacity-50"
                >
                    <MailIcon class="size-4" />
                </span>
            </div>
        </Field>
    }
}
