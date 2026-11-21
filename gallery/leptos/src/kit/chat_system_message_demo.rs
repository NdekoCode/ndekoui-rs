//! The demo of `chat-system-message`, as `app/kit/_demos/chat-demos.tsx`
//! draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::chat_system_message::{
    SystemMessage, SystemMessageCta, SystemMessageCtaVariant, SystemMessageVariant,
};

/// A lost connection with its button, a warning and a failed reply.
#[component]
pub fn SystemMessageDemo() -> impl IntoView {
    let reconnect = SystemMessageCta {
        label: "Reconnect".to_string(),
        on_click: None,
        variant: SystemMessageCtaVariant::Outline,
    };
    let try_again = SystemMessageCta {
        label: "Try again".to_string(),
        on_click: None,
        variant: SystemMessageCtaVariant::Solid,
    };

    view! {
        <div class="flex w-full max-w-md flex-col gap-2">
            <SystemMessage cta=reconnect>"The assistant lost its access to Atlas Docs"</SystemMessage>
            <SystemMessage variant=SystemMessageVariant::Warning fill=true>
                "Two messages left on the free plan today"
            </SystemMessage>
            <SystemMessage variant=SystemMessageVariant::Error fill=true cta=try_again>
                "The reply could not be written"
            </SystemMessage>
        </div>
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> AnyView {
    view! { <SystemMessageDemo /> }.into_any()
}
