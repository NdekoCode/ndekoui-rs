use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const READ_ONLY: &str = concat!(
    "read-only:bg-foreground/[0.03] read-only:shadow-none ",
    "dark:read-only:bg-foreground/[0.02]",
);

/// A flat, tinted field whose text can be read and copied.
#[component]
pub fn Textarea18() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Release notes"</Label>
            <Textarea
                attr:id=id.clone()
                class=READ_ONLY
                default_value="Version 2.4 adds offline drafts and fixes the sync delay on large projects."
                attr:readonly=true
            />
        </div>
    }
}
