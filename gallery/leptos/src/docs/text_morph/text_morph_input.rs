//! `app/docs/text-morph/text-morph-input.tsx` of ndekoui.

use crate::components::core::text_morph::TextMorph;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use leptos::prelude::*;

#[component]
pub fn TextMorphInput() -> impl IntoView {
    let text = RwSignal::new("Craft".to_string());

    view! {
        <div class="flex flex-col items-center justify-end space-y-12">
            <TextMorph text=text class="text-foreground text-5xl font-medium" />
            <Input
                size=ControlSize::Lg
                value=Signal::derive(move || Some(text.get()))
                on_value_change=move |next: String| text.set(next)
                attr:r#type="text"
                attr:aria-label="Word to morph"
                attr:placeholder="Type a word"
            />
        </div>
    }
}
