use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlugIcon;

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
fn erasing_steps(text: &str, typed: Signal<String>) -> Vec<AutoplayStep> {
    let mut remaining = prefixes_of(text);
    remaining.pop();
    remaining.reverse();
    remaining.push(String::new());
    let mut steps = Vec::new();
    for (index, shown) in remaining.into_iter().enumerate() {
        let after = key_delay_of(index, HOLD_MS, ERASE_MS) as f64;
        let mut typed = typed;
        let step = AutoplayStep::new(after, move || typed.set(shown.clone()));
        steps.push(step);
    }
    steps
}

/// Each question typed, held, then erased, one after the other.
fn question_steps(typed: Signal<String>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for question in QUESTIONS {
        let mut written = typed;
        let typing = typing_steps(question, move |text: String| written.set(text), TYPING);
        steps.extend(typing);
        let erasing = erasing_steps(question, typed);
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
fn TypedQuestion(text: String, is_live: bool) -> Element {
    let caret_class = cn(&[CARET, caret_class_of(is_live)]);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "text-muted-foreground/75 pointer-events-none absolute inset-0 px-2 py-1.5 text-base leading-normal select-none",
            "{text}"
            span { class: caret_class }
        }
    }
}

#[component]
fn Hint(is_sent: bool) -> Element {
    let key = hint_key_of(is_sent);
    let app_count = apps().len();
    rsx! {
        Swap { swap_key: key, class: "text-muted-foreground min-w-0 text-xs",
            if !is_sent {
                span { class: "flex items-center gap-1.5",
                    PlugIcon { class: "size-3.5 shrink-0" }
                    span { "Reads from {app_count} connected apps" }
                }
            }
            if is_sent {
                a {
                    href: "#",
                    class: "text-primary-ink focus-visible:ring-ring/25 rounded-sm outline-none hover:underline focus-visible:ring-[3px]",
                    "{HERO.sent_hint}"
                }
            }
        }
    }
}

/// The question box over the orbit: while it is on screen it types its
/// sample questions and takes them back; once a person types and asks, it
/// points to the sign-up.
#[component]
pub fn PromptBox() -> Element {
    let mut question = use_signal(String::new);
    let mut typed = use_signal(String::new);
    let mut is_sent = use_signal(|| false);
    let steps = question_steps(typed);
    let clear_typed = move || typed.set(String::new());
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(clear_typed);
    let autoplay = use_autoplay(steps, options);
    let is_autoplaying = autoplay.is_autoplaying();
    let is_in_view = autoplay.is_in_view();
    let placeholder = placeholder_of(is_autoplaying);
    let announcement = announcement_of(is_sent());
    let change_question = move |value: String| {
        question.set(value);
        is_sent.set(false);
    };
    let send = move |()| {
        let is_blank = question.peek().trim().is_empty();
        if is_blank {
            return;
        }
        is_sent.set(true);
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "w-full max-w-[30rem]",
            PromptInput {
                value: question(),
                on_value_change: change_question,
                on_submit: send,
                class: BOX,
                div { class: "relative",
                    PromptInputTextarea {
                        class: "min-h-[4.5rem] text-base md:text-base",
                        aria_label: HERO.box_label,
                        placeholder,
                    }
                    if is_autoplaying {
                        TypedQuestion { text: typed(), is_live: is_in_view }
                    }
                }
                div { class: "flex min-h-8 items-center justify-between gap-3 ps-2",
                    Hint { is_sent: is_sent() }
                    PromptInputSubmit { send_label: HERO.send_label }
                }
            }
            LiveRegion { message: announcement }
        }
    }
}
