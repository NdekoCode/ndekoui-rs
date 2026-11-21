use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const STRUCK_LABEL: &str = concat!(
    "relative transition-colors duration-200 peer-data-checked:text-muted-foreground ",
    "after:absolute after:inset-x-0 after:top-1/2 after:h-px after:-translate-y-1/2 after:origin-left after:scale-x-0 after:bg-muted-foreground rtl:after:origin-right ",
    "after:transition-[scale] after:duration-200 after:ease-(--ease-standard) peer-data-checked:after:scale-x-100",
);

/// A round success checkbox that draws a line through its task.
#[component]
pub fn Checkbox06() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2 [--primary:var(--success)] [--ring:var(--success)]">
            <Checkbox id=id.clone() default_checked=true class="rounded-full" />
            <Label attr:r#for=id.clone() class=STRUCK_LABEL>"Book the venue"</Label>
        </div>
    }
}
