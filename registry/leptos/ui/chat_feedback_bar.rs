// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A small bar under a reply that asks whether it helped, then thanks the
//! reader.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ThumbsUpIcon, XIcon};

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

/// `text`, or `default` when it is not given. Leptos writes an empty text
/// as a space on the server, so an empty one is none.
fn text_or_default(text: Option<String>, default: &str) -> Option<String> {
    let text = text.unwrap_or_else(|| default.to_string());
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// The text the bar shows: the thanks once the reader chose, else the
/// question.
fn shown_text_of(
    has_chosen: bool,
    title: Option<String>,
    thanks: Option<String>,
) -> Option<String> {
    if has_chosen {
        return text_or_default(thanks, DEFAULT_THANKS);
    }
    text_or_default(title, DEFAULT_TITLE)
}

fn run_if_given(callback: Option<Callback<()>>) {
    if let Some(callback) = callback {
        callback.run(());
    }
}

/// Asks whether a reply helped with a thumb up and a thumb down. Once the
/// reader picks one, the buttons go and the thanks takes the question's
/// place while the bar narrows. `on_close` adds a close button.
#[component]
pub fn FeedbackBar(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The question, "Was this reply helpful?" when it is not given.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// Drawn before the question.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Replaces the title once a choice is made.
    #[prop(into, optional)]
    thanks: MaybeProp<String>,
    #[prop(into, optional)] on_helpful: Option<Callback<()>>,
    #[prop(into, optional)] on_not_helpful: Option<Callback<()>>,
    #[prop(into, optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let choice = RwSignal::new(None::<FeedbackChoice>);
    let has_chosen = Memo::new(move |_| choice.with(Option::is_some));
    let swap_key = Signal::derive(move || has_chosen.get().to_string());
    let shown_text = move || {
        let is_chosen = has_chosen.get();
        let question = title.get();
        let thanks_text = thanks.get();
        shown_text_of(is_chosen, question, thanks_text)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[BAR, &caller_classes])
    };
    let choose_helpful = move |_| {
        choice.set(Some(FeedbackChoice::Helpful));
        run_if_given(on_helpful);
    };
    let choose_not_helpful = move |_| {
        choice.set(Some(FeedbackChoice::NotHelpful));
        run_if_given(on_not_helpful);
    };
    let close = move |_| run_if_given(on_close);
    let icon_view = icon.map(|icon| icon.run());
    let choices = move || {
        let is_asking = !has_chosen.get();
        is_asking.then(|| {
            view! {
                <span class="flex items-center gap-0.5 pe-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Helpful"
                        on_click=choose_helpful
                        class="text-muted-foreground"
                    >
                        <ThumbsUpIcon />
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        attr:aria-label="Not helpful"
                        on_click=choose_not_helpful
                        class="text-muted-foreground"
                    >
                        <ThumbsUpIcon class="rotate-180" />
                    </Button>
                </span>
            }
        })
    };
    let has_close = on_close.is_some();
    let close_button = has_close.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Close"
                on_click=close
                class="text-muted-foreground me-1.5"
            >
                <XIcon />
            </Button>
        }
    });

    view! {
        <div data-slot="feedback-bar" class=classes>
            <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="flex items-center">
                <span class="flex items-center gap-3 py-2.5 ps-4 pe-2">
                    {icon_view}
                    <span aria-live="polite" class="text-foreground font-medium whitespace-nowrap">
                        <Swap swap_key=swap_key>{shown_text}</Swap>
                    </span>
                </span>
                {choices}
            </AnimatedSize>
            {close_button}
        </div>
    }
}
