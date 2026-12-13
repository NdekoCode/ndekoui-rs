use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const COPIED_FOR_MS: u64 = 1500;

fn label_of(is_copied: bool, label: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label.to_string()
}

fn glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

/// A button that copies a text and says so for a moment, its icon and its
/// label swapping to "Copied".
#[component]
pub fn CopyLabelButton(
    #[prop(into)] text: Signal<String>,
    /// What the button copies, as an action: "Copy query".
    label: &'static str,
    /// Shows "Copied" for a demonstration that presses the button, without
    /// touching the clipboard.
    #[prop(into, optional)]
    is_copied: Signal<bool>,
    /// Shows the button held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let own_copied = RwSignal::new(false);
    let timeouts = use_timeouts();
    let shown_copied = Signal::derive(move || {
        let is_own = own_copied.get();
        is_own || is_copied.get()
    });
    let shown_label = Signal::derive(move || label_of(shown_copied.get(), label));
    let glyph_key = Signal::derive(move || shown_copied.get().to_string());
    let glyph = move || glyph_of(shown_copied.get());
    let classes = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_pressed.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[pressed, &caller_classes])
    });
    let copy = move |_| {
        let copied_text = text.get_untracked();
        spawn_local(async move {
            let is_written = write_text(&copied_text).await;
            if !is_written {
                return;
            }
            own_copied.try_set(true);
            timeouts.schedule(move || own_copied.set(false), COPIED_FOR_MS);
        });
    };
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            on_click=copy
            class=classes
        >
            <Swap swap_key=glyph_key>{glyph}</Swap>
            <Swap swap_key=shown_label>{move || shown_label.get()}</Swap>
        </Button>
    }
}
