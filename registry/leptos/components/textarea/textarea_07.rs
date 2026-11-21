use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const FILLED: &str = concat!(
    "bg-foreground/[0.04] shadow-none ring-transparent ",
    "dark:bg-foreground/[0.06] dark:ring-transparent ",
    "focus-visible:bg-card dark:focus-visible:bg-foreground/[0.04]",
);

/// A tinted field without an outline until it takes focus.
#[component]
pub fn Textarea07() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Note to self"</Label>
            <Textarea attr:id=id.clone() attr:placeholder="Jot something down" class=FILLED />
        </div>
    }
}
