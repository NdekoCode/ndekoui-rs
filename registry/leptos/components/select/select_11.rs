use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// Options gathered under frontend and backend headings.
#[component]
pub fn Select11() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Technology"</Label>
            <SelectNative attr:id=id.clone()>
                <optgroup label="Frontend">
                    <option value="react">"React"</option>
                    <option value="vue">"Vue"</option>
                    <option value="angular">"Angular"</option>
                </optgroup>
                <optgroup label="Backend">
                    <option value="nodejs">"Node.js"</option>
                    <option value="python">"Python"</option>
                    <option value="java">"Java"</option>
                </optgroup>
            </SelectNative>
        </div>
    }
}
