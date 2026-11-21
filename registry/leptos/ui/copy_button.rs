use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const COPIED_FOR_MS: u64 = 1600;

fn accessible_label_of(is_copied: bool, label: String) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label
}

fn glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
}

/// A small ghost button that copies `text`: for a moment, its copy icon
/// gives way to a check and screen readers hear "Copied".
#[component]
pub fn CopyButton(
    /// The text the button copies.
    #[prop(into)]
    text: Signal<String>,
    /// What the button copies, as an action: "Copy the command".
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let timeouts = use_timeouts();
    let accessible_label = move || {
        let copied = is_copied.get();
        accessible_label_of(copied, label.get())
    };
    let copy = move |_| {
        let copied_text = text.get_untracked();
        spawn_local(async move {
            let has_written = write_text(&copied_text).await;
            if !has_written {
                return;
            }
            is_copied.try_set(true);
            let reset = move || {
                is_copied.try_set(false);
            };
            timeouts.schedule(reset, COPIED_FOR_MS);
        });
    };
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["text-muted-foreground size-6", &caller_classes])
    });
    let glyph_key = Signal::derive(move || is_copied.get().to_string());

    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=accessible_label
            on_click=copy
            class=classes
        >
            <Swap swap_key=glyph_key>{move || glyph_of(is_copied.get())}</Swap>
        </Button>
    }
}
