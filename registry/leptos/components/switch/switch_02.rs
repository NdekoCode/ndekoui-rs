use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SMALL_SWITCH: &str = concat!(
    "h-4 w-6 ",
    "[&_[data-slot=switch-thumb]]:size-3 ",
    "[&_[data-slot=switch-thumb][data-checked]]:translate-x-2 ",
    "active:[&_[data-slot=switch-thumb]]:w-4 ",
    "active:[&_[data-slot=switch-thumb][data-checked]]:translate-x-1",
);

/// A smaller track and thumb for dense rows.
#[component]
pub fn Switch02() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch id=id.clone() class=SMALL_SWITCH />
            <Label attr:r#for=id.clone() class="sr-only">"Compact mode"</Label>
        </div>
    }
}
