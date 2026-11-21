// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A small bar under a reply that asks whether it helped, then thanks the
//! reader.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ThumbsUpIcon, XIcon};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const BAR: &str = "bg-card hairline-ring ring-border inline-flex items-center rounded-xl text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DEFAULT_TITLE: &str = "Was this reply helpful?";

const DEFAULT_THANKS: &str = "Thanks for telling us";

/// What the reader answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedbackChoice {
    /// The reply helped.
    Helpful,
    /// The reply did not help.
    NotHelpful,
}

/// The text the bar shows: the thanks once the reader chose, else the
/// question.
fn shown_text_of(has_chosen: bool, title: String, thanks: String) -> String {
    if has_chosen {
        return thanks;
    }
    title
}

fn call_if_given(handler: Option<EventHandler<()>>) {
    if let Some(handler) = handler {
        handler.call(());
    }
}

/// Asks whether a reply helped with a thumb up and a thumb down. Once the
/// reader picks one, the buttons go and the thanks takes the question's
/// place while the bar narrows. `on_close` adds a close button.
#[component]
pub fn FeedbackBar(
    #[props(into)] class: Option<String>,
    /// The question.
    #[props(into, default = DEFAULT_TITLE.to_string())]
    title: String,
    /// Drawn before the question.
    icon: Option<Element>,
    /// Replaces the title once a choice is made.
    #[props(into, default = DEFAULT_THANKS.to_string())]
    thanks: String,
    on_helpful: Option<EventHandler<()>>,
    on_not_helpful: Option<EventHandler<()>>,
    on_close: Option<EventHandler<()>>,
) -> Element {
    let mut choice = use_signal(|| None::<FeedbackChoice>);
    let has_chosen = choice.read().is_some();
    let is_asking = !has_chosen;
    let has_close = on_close.is_some();
    let swap_key = has_chosen.to_string();
    let shown_text = shown_text_of(has_chosen, title, thanks);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BAR, &caller_classes]);
    let choose_helpful = move |_| {
        choice.set(Some(FeedbackChoice::Helpful));
        call_if_given(on_helpful);
    };
    let choose_not_helpful = move |_| {
        choice.set(Some(FeedbackChoice::NotHelpful));
        call_if_given(on_not_helpful);
    };
    let close = move |_| call_if_given(on_close);

    rsx! {
        div { "data-slot": "feedback-bar", class: classes,
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "flex items-center",
                span { class: "flex items-center gap-3 py-2.5 ps-4 pe-2",
                    {icon}
                    span {
                        aria_live: "polite",
                        class: "text-foreground font-medium whitespace-nowrap",
                        Swap { swap_key, "{shown_text}" }
                    }
                }
                if is_asking {
                    span { class: "flex items-center gap-0.5 pe-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "Helpful",
                            onclick: choose_helpful,
                            class: "text-muted-foreground",
                            ThumbsUpIcon {}
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "Not helpful",
                            onclick: choose_not_helpful,
                            class: "text-muted-foreground",
                            ThumbsUpIcon { class: "rotate-180" }
                        }
                    }
                }
            }
            if has_close {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Close",
                    onclick: close,
                    class: "text-muted-foreground me-1.5",
                    XIcon {}
                }
            }
        }
    }
}
