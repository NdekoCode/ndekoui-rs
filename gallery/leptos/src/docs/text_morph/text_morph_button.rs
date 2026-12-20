//! `app/docs/text-morph/text-morph-button.tsx` of ndekoui.

use crate::components::core::text_morph::TextMorph;
use crate::components::ui::button::{Button, ButtonSize};
use leptos::prelude::*;

fn next_label_of(label: &str) -> &'static str {
    if label == "Continue" {
        return "Confirm";
    }
    "Continue"
}

#[component]
pub fn TextMorphButton() -> impl IntoView {
    let text = RwSignal::new("Continue");
    let label = Signal::derive(move || text.get().to_string());

    view! {
        <Button
            size=ButtonSize::Lg
            class="w-[120px]"
            on_click=move |_| text.update(|text| *text = next_label_of(text))
        >
            <TextMorph text=label />
        </Button>
    }
}
