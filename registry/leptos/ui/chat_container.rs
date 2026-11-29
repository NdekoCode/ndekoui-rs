// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
pub use ndekoui_leptos::stick_to_bottom::StickToBottom as ChatContainerContext;
use ndekoui_leptos::stick_to_bottom::{ScrollBehaviour, StickBehaviours, use_stick_to_bottom};
use ndekoui_leptos::use_prefers_reduced_motion;

const ROOT: &str = "relative flex min-h-0 flex-col";

const SCROLL: &str = "overscroll-contain [scrollbar-color:color-mix(in_oklab,var(--foreground)_20%,transparent)_transparent] [scrollbar-width:thin]";

const CONTENT: &str = "flex w-full flex-col";

const SCROLL_ANCHOR: &str = "h-px w-full shrink-0 scroll-mt-4";

/// The style use-stick-to-bottom gives the element that scrolls.
const SCROLL_STYLE: &str = "height: 100%; width: 100%; scrollbar-gutter: stable both-edges;";

fn scroll_behaviour_of(should_reduce_motion: bool) -> ScrollBehaviour {
    if should_reduce_motion {
        return ScrollBehaviour::Instant;
    }
    ScrollBehaviour::SMOOTH
}

/// The list jumps to its first height, then follows its content with a
/// spring, or at once with reduced motion.
fn behaviours_of(should_reduce_motion: bool) -> StickBehaviours {
    let resize = scroll_behaviour_of(should_reduce_motion);
    StickBehaviours {
        initial: ScrollBehaviour::Instant,
        resize,
    }
}

/// A chat list that keeps its newest message in view: while the reader is
/// at its bottom, each new message scrolls it down; scrolling up lets go,
/// and scrolling back near the bottom takes hold again. Its parts read the
/// list with `use_chat_container`. Attributes added with `attr:` land on
/// the root.
#[component]
pub fn ChatContainerRoot(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Receives the list's handle, for a composer that sits outside the
    /// list, as React's `contextRef`.
    #[prop(optional)]
    context_ref: Option<RwSignal<Option<ChatContainerContext>>>,
    children: Children,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let behaviours = Signal::derive(move || behaviours_of(should_reduce_motion.get()));
    let stick = use_stick_to_bottom(behaviours);
    if let Some(context_ref) = context_ref {
        context_ref.set(Some(stick));
    }
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    };

    view! {
        <div data-slot="chat-container" role="log" class=classes>
            <Provider value=stick>{children()}</Provider>
        </div>
    }
}

/// The element that scrolls, and the content inside it. Attributes added
/// with `attr:` land on the element that scrolls.
#[component]
pub fn ChatContainerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes of the element that scrolls.
    #[prop(into, optional)]
    scroll_class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let stick = use_chat_container();
    let scroll_classes = move || {
        let caller_class = scroll_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SCROLL, &caller_classes])
    };
    let content_classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    };

    view! {
        <div node_ref=stick.scroll_node() style=SCROLL_STYLE class=scroll_classes>
            <div
                data-slot="chat-container-content"
                node_ref=stick.content_node()
                class=content_classes
            >
                {children()}
            </div>
        </div>
    }
}

/// An empty line at the end of the list, for a scroll into view to aim at.
#[component]
pub fn ChatContainerScrollAnchor(
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SCROLL_ANCHOR, &caller_classes])
    };

    view! { <div data-slot="chat-container-scroll-anchor" aria-hidden="true" class=classes></div> }
}

/// The list around the caller, as `useChatContainer`: `is_at_bottom()`,
/// `scroll_to_bottom()`, `stop_scroll()` and the rest.
pub fn use_chat_container() -> ChatContainerContext {
    expect_context::<ChatContainerContext>()
}
