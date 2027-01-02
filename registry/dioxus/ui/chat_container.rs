#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::stick_to_bottom::StickToBottom as ChatContainerContext;
use ndekoui_dioxus::stick_to_bottom::{ScrollBehaviour, StickBehaviours, use_stick_to_bottom};
use ndekoui_dioxus::use_prefers_reduced_motion;

const ROOT: &str = "relative flex min-h-0 flex-col";

const SCROLL: &str = "focus-visible:ring-ring/25 overscroll-contain outline-none focus-visible:ring-[3px] focus-visible:ring-inset [scrollbar-color:color-mix(in_oklab,var(--foreground)_20%,transparent)_transparent] [scrollbar-width:thin]";

const CONTENT: &str = "flex w-full flex-col";

const SCROLL_ANCHOR: &str = "h-px w-full shrink-0 scroll-mt-4";

const SCROLL_STYLE: &str = "height: 100%; width: 100%; scrollbar-gutter: stable both-edges;";

fn scroll_behaviour_of(should_reduce_motion: bool) -> ScrollBehaviour {
    if should_reduce_motion {
        return ScrollBehaviour::Instant;
    }
    ScrollBehaviour::SMOOTH
}

fn behaviours_of(should_reduce_motion: bool) -> StickBehaviours {
    let resize = scroll_behaviour_of(should_reduce_motion);
    StickBehaviours {
        initial: ScrollBehaviour::Instant,
        resize,
    }
}

#[component]
pub fn ChatContainerRoot(
    #[props(into)] class: Option<String>,
    context_ref: Option<Signal<Option<ChatContainerContext>>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let behaviours = behaviours_of(should_reduce_motion());
    let stick = use_stick_to_bottom(behaviours);
    use_context_provider(|| stick);
    use_effect(move || {
        let Some(mut context_ref) = context_ref else {
            return;
        };
        context_ref.set(Some(stick));
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);

    rsx! {
        div {
            "data-slot": "chat-container",
            role: "log",
            class: classes,
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn ChatContainerContent(
    #[props(into)] class: Option<String>,
    #[props(into)] scroll_class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let stick = use_chat_container();
    let caller_scroll_classes = scroll_class.unwrap_or_default();
    let scroll_classes = cn(&[SCROLL, &caller_scroll_classes]);
    let caller_classes = class.unwrap_or_default();
    let content_classes = cn(&[CONTENT, &caller_classes]);

    rsx! {
        div {
            tabindex: "0",
            style: SCROLL_STYLE,
            class: scroll_classes,
            "data-ndekoui-stick": stick.scroll_mark(),
            onmounted: move |event| stick.on_mounted(event),
            div {
                "data-slot": "chat-container-content",
                class: content_classes,
                "data-ndekoui-stick-content": stick.content_mark(),
                ..attributes,
                {children}
            }
        }
    }
}

#[component]
pub fn ChatContainerScrollAnchor(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SCROLL_ANCHOR, &caller_classes]);

    rsx! {
        div {
            "data-slot": "chat-container-scroll-anchor",
            "aria-hidden": "true",
            class: classes,
            ..attributes,
        }
    }
}

pub fn use_chat_container() -> ChatContainerContext {
    use_context::<ChatContainerContext>()
}
