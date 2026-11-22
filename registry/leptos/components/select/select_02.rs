use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A disabled first option asks for a choice until one is made.
#[component]
pub fn Select02() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Team size"</Label>
            <SelectNative attr:id=id.clone()>
                <option value="" disabled=true selected=true>"Pick a team size"</option>
                <option value="small">"1 to 5 people"</option>
                <option value="medium">"6 to 10 people"</option>
                <option value="large">"More than 10 people"</option>
            </SelectNative>
        </div>
    }
}
