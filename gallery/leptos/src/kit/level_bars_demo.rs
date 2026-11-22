//! The level bars' demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;

/// `listenLabelOf`: what the button says.
fn listen_label_of(is_listening: bool) -> &'static str {
    if is_listening {
        return "Stop";
    }
    "Speak"
}

/// Bars that follow a simulated voice while the button listens.
#[component]
pub fn LevelBarsDemo() -> impl IntoView {
    let is_listening = RwSignal::new(false);
    let label = move || listen_label_of(is_listening.get());
    let is_listening_text = move || is_listening.get().to_string();
    let toggle = move |_| is_listening.update(|current| *current = !*current);

    view! {
        <div class="flex items-center gap-3 text-[13px]">
            <LevelBars is_active=is_listening intensity=1.0 count=20 />
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-pressed=is_listening_text
                on_click=toggle
            >
                {label}
            </Button>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <LevelBarsDemo /> }.into_any()
}
