use leptos::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

#[component]
pub fn LabelDemo() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-5">
            <div class="flex flex-col gap-1.5">
                <Label attr:r#for="kit-label-project">"Project name"</Label>
                <Input id="kit-label-project" attr:placeholder="Website redesign" />
            </div>
            <Label>
                <Checkbox default_checked=true />
                "Notify the team"
            </Label>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <LabelDemo /> }.into_any()
}
