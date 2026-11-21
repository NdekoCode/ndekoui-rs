use leptos::prelude::*;
use ndekoui_leptos::icons::SendIcon;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

/// A send button inside the end of a newsletter field.
#[component]
pub fn Input19() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Newsletter"</FieldLabel>
            <div class="relative">
                <Input class="pe-8" attr:r#type="email" attr:placeholder="you@example.com" />
                <button type="submit" class=FIELD_BUTTON aria-label="Subscribe">
                    <SendIcon class="size-4" />
                </button>
            </div>
        </Field>
    }
}
