use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlugIcon;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::live_region::LiveRegion;

use super::data::{HERO, QUESTIONS, apps};

const BEFORE_TYPING_MS: f64 = 350.0;

const TYPE_MS: f64 = 38.0;

const HOLD_MS: u64 = 1600;

const ERASE_MS: u64 = 14;

const LOOP_AFTER_MS: f64 = 500.0;

const BOX: &str = "dark:bg-card cursor-text rounded-2xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.16)]";

const CARET: &str =
    "bg-foreground/60 ms-px inline-block h-[1.15em] w-0.5 translate-y-[0.2em] rounded-full";

const TYPING: TypingOptions = TypingOptions {
    start_after: BEFORE_TYPING_MS,
    character_ms: TYPE_MS,
};

/// One step per character taken back, the full text held first, down to
/// an empty field.
fn erasing_steps(text: &str, write: Callback<String>) -> Vec<AutoplayStep> {
    let mut remaining = prefixes_of(text);
    remaining.pop();
    remaining.reverse();
    remaining.push(String::new());
    let mut steps = Vec::new();
    for (index, typed) in remaining.into_iter().enumerate() {
        let after = key_delay_of(index, HOLD_MS, ERASE_MS) as f64;
        let step = AutoplayStep::new(after, move || write.run(typed.clone()));
        steps.push(step);
    }
    steps
}

/// Each question typed, held, then erased, one after the other.
fn question_steps(write: Callback<String>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for question in QUESTIONS {
        let typing = typing_steps(question, write, TYPING);
        steps.extend(typing);
        let erasing = erasing_steps(question, write);
        steps.extend(erasing);
    }
    steps
}

fn placeholder_of(is_autoplaying: bool) -> &'static str {
    if is_autoplaying {
        return "";
    }
    QUESTIONS[0]
}

fn hint_key_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "sent";
    }
    "idle"
}

fn announcement_of(is_sent: bool) -> &'static str {
    if is_sent {
        return HERO.sent_announcement;
    }
    ""
}

fn caret_class_of(is_live: bool) -> &'static str {
    if is_live {
        return "animate-pulse";
    }
    ""
}

/// Sits over the empty field and uses its metrics, so the typed question
/// lands where a person's would.
#[component]
fn TypedQuestion(text: RwSignal<String>, is_live: Signal<bool>) -> impl IntoView {
    let caret_class = move || cn(&[CARET, caret_class_of(is_live.get())]);
    // React draws nothing for an empty text, Leptos a space.
    let shown_text = move || {
        let typed = text.get();
        let has_text = !typed.is_empty();
        has_text.then_some(typed)
    };
    view! {
        <span
            aria-hidden="true"
            class="text-muted-foreground/75 pointer-events-none absolute inset-0 px-2 py-1.5 text-base leading-normal select-none"
        >
            {shown_text}
            <span class=caret_class />
        </span>
    }
}

#[component]
fn Hint(is_sent: RwSignal<bool>) -> impl IntoView {
    let key = Signal::derive(move || hint_key_of(is_sent.get()).to_string());
    let app_count = apps().len();
    let content = move || {
        if is_sent.get() {
            return view! {
                <a
                    href="#"
                    class="text-primary-ink focus-visible:ring-ring/25 rounded-sm outline-none hover:underline focus-visible:ring-[3px]"
                >
                    {HERO.sent_hint}
                </a>
            }
            .into_any();
        }
        view! {
            <span class="flex items-center gap-1.5">
                <PlugIcon class="size-3.5 shrink-0" />
                <span>"Reads from " {app_count} " connected apps"</span>
            </span>
        }
        .into_any()
    };
    view! {
        <Swap swap_key=key class="text-muted-foreground min-w-0 text-xs">
            {content}
        </Swap>
    }
}

/// The question box over the orbit: while it is on screen it types its
/// sample questions and takes them back; once a person types and asks, it
/// points to the sign-up.
#[component]
pub fn PromptBox() -> impl IntoView {
    let question = RwSignal::new(String::new());
    let typed = RwSignal::new(String::new());
    let is_sent = RwSignal::new(false);
    let write = Callback::new(move |text: String| typed.set(text));
    let steps = question_steps(write);
    let clear_typed = move || typed.set(String::new());
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(clear_typed);
    let autoplay = use_autoplay::<html::Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let is_in_view = autoplay.is_in_view;
    let placeholder = move || placeholder_of(is_autoplaying.get());
    let announcement = Signal::derive(move || announcement_of(is_sent.get()).to_string());
    let current_question = Signal::derive(move || Some(question.get()));
    let change_question = Callback::new(move |value: String| {
        question.set(value);
        is_sent.set(false);
    });
    let send = Callback::new(move |()| {
        let has_text = question.with(|text| !text.trim().is_empty());
        if !has_text {
            return;
        }
        is_sent.set(true);
    });
    view! {
        <div node_ref=autoplay.node_ref class="w-full max-w-[30rem]">
            <PromptInput
                value=current_question
                on_value_change=change_question
                on_submit=send
                class=BOX
            >
                <div class="relative">
                    <PromptInputTextarea
                        class="min-h-[4.5rem] text-base md:text-base"
                        attr:aria-label=HERO.box_label
                        attr:placeholder=placeholder
                    />
                    <Show when=move || is_autoplaying.get()>
                        <TypedQuestion text=typed is_live=is_in_view />
                    </Show>
                </div>
                <div class="flex min-h-8 items-center justify-between gap-3 ps-2">
                    <Hint is_sent=is_sent />
                    <PromptInputSubmit send_label=HERO.send_label />
                </div>
            </PromptInput>
            <LiveRegion message=announcement />
        </div>
    }
}
