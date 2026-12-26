#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::chat_motion::Fold;

const TRIGGER: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex cursor-pointer items-center gap-1 rounded-md text-[13px] transition-colors outline-none focus-visible:ring-[3px]";
const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";
const CONTENT: &str =
    "border-foreground/10 text-muted-foreground mt-2 border-s-2 ps-3 text-[13px] leading-relaxed";
const MARKDOWN: &str = "text-muted-foreground text-[13px]";

#[derive(Clone, PartialEq)]
pub struct ReasoningContext {
    pub is_open: Memo<bool>,
    pub on_open_change: Callback<bool>,
    pub content_id: String,
}

pub fn use_reasoning_context() -> ReasoningContext {
    try_consume_context::<ReasoningContext>()
        .expect("useReasoningContext must be used within a Reasoning")
}

#[component]
pub fn Reasoning(
    #[props(into)] class: Option<String>,
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] is_streaming: bool,
    children: Element,
) -> Element {
    let mut internal_open = use_signal(|| default_open || is_streaming);
    let mut was_streaming = use_signal(|| is_streaming);
    let is_open = use_memo(use_reactive!(|open| {
        let held_open = internal_open();
        open.unwrap_or(held_open)
    }));
    use_effect(use_reactive!(|is_streaming, open| {
        let previous = *was_streaming.peek();
        if previous == is_streaming {
            return;
        }
        was_streaming.set(is_streaming);
        let is_controlled = open.is_some();
        if !is_controlled {
            internal_open.set(is_streaming);
        }
    }));
    let change_open = use_callback(move |next_open: bool| {
        let is_controlled = open.is_some();
        if !is_controlled {
            internal_open.set(next_open);
        }
        let Some(on_open_change) = on_open_change else {
            return;
        };
        on_open_change.call(next_open);
    });
    let content_id = use_id();
    use_context_provider(|| ReasoningContext {
        is_open,
        on_open_change: change_open,
        content_id,
    });

    rsx! {
        div { "data-slot": "reasoning", class, {children} }
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

#[component]
pub fn ReasoningTrigger(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let reasoning = use_reasoning_context();
    let is_open = (reasoning.is_open)();
    let on_open_change = reasoning.on_open_change;
    let toggle = move |_| {
        let next_open = !is_open;
        on_open_change.call(next_open);
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TRIGGER, &caller_classes]);
    let turn = chevron_turn_of(is_open);
    let chevron_classes = cn(&[CHEVRON, turn]);

    rsx! {
        button {
            r#type: "button",
            "data-slot": "reasoning-trigger",
            aria_expanded: is_open,
            aria_controls: reasoning.content_id,
            onclick: toggle,
            class: classes,
            ..attributes,
            {children}
            ChevronDownIcon { class: chevron_classes }
        }
    }
}

#[component]
pub fn ReasoningContent(
    #[props(into)] markdown: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(into)] content_class: Option<String>,
    children: Option<Element>,
) -> Element {
    let reasoning = use_reasoning_context();
    let is_open = (reasoning.is_open)();
    let caller_classes = content_class.unwrap_or_default();
    let classes = cn(&[CONTENT, &caller_classes]);

    rsx! {
        Fold { open: is_open, id: reasoning.content_id, class,
            div { "data-slot": "reasoning-content", class: classes,
                if let Some(text) = markdown {
                    Markdown { class: MARKDOWN, text }
                } else if let Some(own_children) = children {
                    {own_children}
                }
            }
        }
    }
}
