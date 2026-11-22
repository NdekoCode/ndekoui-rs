//! The live region's demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

const ANNOUNCEMENTS: [&str; 3] = [
    "Approved: send the credit request",
    "The run finished in 9.4s",
    "Two requests wait for you",
];

/// The announcement after `current`, from the first again after the last.
fn next_index_of(current: Option<usize>) -> usize {
    let Some(current) = current else {
        return 0;
    };
    let next = current + 1;
    next % ANNOUNCEMENTS.len()
}

fn message_of(index: Option<usize>) -> String {
    let Some(index) = index else {
        return String::new();
    };
    ANNOUNCEMENTS[index].to_string()
}

/// A button that announces the next change, and the line screen readers
/// hear, shown for sighted readers too.
#[component]
pub fn LiveRegionDemo() -> impl IntoView {
    let index = RwSignal::new(None::<usize>);
    let message = Signal::derive(move || message_of(index.get()));
    let has_message = move || index.get().is_some();
    let announce = move |_| {
        let next = next_index_of(index.get_untracked());
        index.set(Some(next));
    };

    view! {
        <div class="flex flex-col items-start gap-2 text-[13px]">
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=announce
            >
                "Announce a change"
            </Button>
            <Show when=has_message>
                <p class="text-muted-foreground">"Screen readers hear: " {message}</p>
            </Show>
            <LiveRegion message=message />
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <LiveRegionDemo /> }.into_any()
}
