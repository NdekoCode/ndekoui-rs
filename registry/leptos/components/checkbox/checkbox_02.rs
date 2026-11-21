use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A select all box that starts half checked.
#[component]
pub fn Checkbox02() -> impl IntoView {
    let is_checked = RwSignal::new(false);
    let is_indeterminate = RwSignal::new(true);
    let id = use_id();
    let checked = Signal::derive(move || is_checked.get());
    let indeterminate = Signal::derive(move || is_indeterminate.get());
    let change_checked = move |next_checked: bool| {
        is_indeterminate.set(false);
        is_checked.set(next_checked);
    };
    view! {
        <div class="flex items-center gap-2">
            <Checkbox
                id=id.clone()
                checked=checked
                indeterminate=indeterminate
                on_checked_change=change_checked
            />
            <Label attr:r#for=id.clone()>"Select all tasks"</Label>
        </div>
    }
}
