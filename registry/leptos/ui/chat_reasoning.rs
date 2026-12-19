// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::chat_motion::Fold;

const TRIGGER: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex cursor-pointer items-center gap-1 rounded-md text-[13px] transition-colors outline-none focus-visible:ring-[3px]";
const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";
const CONTENT: &str =
    "border-foreground/10 text-muted-foreground mt-2 border-s-2 ps-3 text-[13px] leading-relaxed";
const MARKDOWN: &str = "text-muted-foreground text-[13px]";

/// What the parts of a [`Reasoning`] share: whether it is open, how to
/// open or fold it, and the id of its content.
#[derive(Clone)]
pub struct ReasoningContext {
    pub is_open: Signal<bool>,
    pub on_open_change: Callback<bool>,
    pub content_id: String,
}

/// The state of the [`Reasoning`] around the caller.
pub fn use_reasoning_context() -> ReasoningContext {
    use_context::<ReasoningContext>().expect("useReasoningContext must be used within a Reasoning")
}

/// The assistant's reasoning, folded under a trigger.
#[component]
pub fn Reasoning(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Whether it is open, for a caller that holds it.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether it starts open, when the caller does not hold it.
    #[prop(optional)]
    default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Opens the reasoning while it streams and folds it once the answer
    /// starts. Only when the caller does not hold it.
    #[prop(into, optional)]
    is_streaming: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let starts_streaming = is_streaming.get_untracked();
    let starts_open = default_open || starts_streaming;
    let internal_open = RwSignal::new(starts_open);
    let was_streaming = StoredValue::new(starts_streaming);
    let is_open = Signal::derive(move || {
        let held = open.get();
        held.unwrap_or_else(|| internal_open.get())
    });
    Effect::new(move |_| {
        let streaming = is_streaming.get();
        let previous = was_streaming.get_value();
        if previous == streaming {
            return;
        }
        was_streaming.set_value(streaming);
        let is_controlled = open.with_untracked(Option::is_some);
        if !is_controlled {
            internal_open.set(streaming);
        }
    });
    let change_open = Callback::new(move |next_open: bool| {
        let is_controlled = open.with_untracked(Option::is_some);
        if !is_controlled {
            internal_open.set(next_open);
        }
        let Some(on_open_change) = on_open_change else {
            return;
        };
        on_open_change.run(next_open);
    });
    let reasoning = ReasoningContext {
        is_open,
        on_open_change: change_open,
        content_id: use_id(),
    };

    // The provider gives each reasoning its own owner, so two of them side
    // by side keep their own state.
    view! {
        <Provider value=reasoning>
            // A plain attribute: `class=` writes an empty one without a class.
            <div data-slot="reasoning" {..custom_attribute("class", move || class.get())}>
                {children()}
            </div>
        </Provider>
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// The button that opens or folds the reasoning. Attributes added with
/// `attr:` land on it.
#[component]
pub fn ReasoningTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let reasoning = use_reasoning_context();
    let is_open = reasoning.is_open;
    let on_open_change = reasoning.on_open_change;
    let toggle = move |_| {
        let next_open = !is_open.get_untracked();
        on_open_change.run(next_open);
    };
    let expanded = move || {
        let shown_open = is_open.get();
        shown_open.to_string()
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TRIGGER, &caller_classes])
    };
    let chevron_classes = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });

    view! {
        <button
            type="button"
            data-slot="reasoning-trigger"
            aria-expanded=expanded
            aria-controls=reasoning.content_id
            on:click=toggle
            class=classes
        >
            {children()}
            <ChevronDownIcon class=chevron_classes />
        </button>
    }
}

/// The folding reasoning: Markdown text, or the caller's own children.
#[component]
pub fn ReasoningContent(
    /// The reasoning as Markdown, React's `markdown` flag with a string
    /// child. Drawn in place of the children.
    #[prop(into, optional)]
    markdown: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] content_class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let reasoning = use_reasoning_context();
    let classes = move || {
        let caller_class = content_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    };
    let has_markdown = markdown.with_untracked(Option::is_some);
    let body = if has_markdown {
        let text = Signal::derive(move || {
            let given = markdown.get();
            given.unwrap_or_default()
        });
        view! { <Markdown class=MARKDOWN text=text /> }.into_any()
    } else {
        let own_children = children.map(|children| children());
        own_children.into_any()
    };

    view! {
        <Fold open=reasoning.is_open id=reasoning.content_id class=class>
            <div data-slot="reasoning-content" class=classes>
                {body}
            </div>
        </Fold>
    }
}
