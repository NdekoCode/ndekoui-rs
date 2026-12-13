use leptos::ev::MouseEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const COPIED_FOR_MS: u64 = 1500;

fn accessible_label_of(is_copied: bool, label: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label.to_string()
}

fn glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
}

/// A copy icon button with its own tooltip, for a message's row of
/// actions: the button is the tooltip's trigger, as React's
/// `MessageAction` renders its child.
#[component]
pub fn CopyAction(
    #[prop(into)] text: Signal<String>,
    /// What the button copies, as an action: "Copy the answer".
    label: &'static str,
    /// What the tooltip says.
    tooltip: &'static str,
    #[prop(into, optional)] on_copied: Option<Callback<()>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let timeouts = use_timeouts();
    let accessible_label = move || accessible_label_of(is_copied.get(), label);
    let glyph_key = Signal::derive(move || is_copied.get().to_string());
    let glyph = move || glyph_of(is_copied.get());
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        cn(&[&look, "text-muted-foreground", &caller_classes])
    });
    let copy = move |_: MouseEvent| {
        let copied_text = text.get_untracked();
        spawn_local(async move {
            let is_written = write_text(&copied_text).await;
            if !is_written {
                return;
            }
            is_copied.try_set(true);
            if let Some(on_copied) = on_copied {
                on_copied.run(());
            }
            timeouts.schedule(move || is_copied.set(false), COPIED_FOR_MS);
        });
    };
    view! {
        <Tooltip>
            <TooltipTrigger class=classes on_click=copy attr:aria-label=accessible_label>
                <Swap swap_key=glyph_key>{glyph}</Swap>
            </TooltipTrigger>
            <TooltipContent>{tooltip}</TooltipContent>
        </Tooltip>
    }
}
