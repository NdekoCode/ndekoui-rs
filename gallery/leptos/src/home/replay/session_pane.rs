//! The conversation, kept to its newest lines: the older ones leave by the
//! top, as in a terminal (`app/_home/replay/session-pane.tsx`).

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::script::{CHARACTER_MS, OutputTone, PROMPT_AT, PROMPT_TEXT, SESSION, SessionLine};

const LINE_IN: &str = "animate-line-in motion-reduce:animate-none";

/// The caret stays a moment after the last letter, as when someone reads
/// what they typed.
const CARET_LINGER_MS: f64 = 500.0;

fn tone_class_of(tone: OutputTone) -> &'static str {
    match tone {
        OutputTone::Muted => "text-muted-foreground",
        OutputTone::Default => "text-foreground",
        OutputTone::Success => "text-success-foreground",
    }
}

fn typed_at(elapsed: f64) -> String {
    let typing_ms = (elapsed - PROMPT_AT).max(0.0);
    let typed_count = (typing_ms / CHARACTER_MS).floor() as usize;
    PROMPT_TEXT.chars().take(typed_count).collect()
}

fn is_caret_shown_at(elapsed: f64) -> bool {
    let letters = PROMPT_TEXT.chars().count();
    let typing_ends_at = PROMPT_AT + letters as f64 * CHARACTER_MS;
    elapsed < typing_ends_at + CARET_LINGER_MS
}

fn call_dot_class_of(is_done: bool) -> String {
    let mut tone = "bg-foreground/35";
    if is_done {
        tone = "bg-success";
    }
    cn(&[
        "mt-[0.45em] size-1.5 shrink-0 rounded-full transition-colors duration-200",
        tone,
    ])
}

/// The prompt box is there from the first frame, empty, waiting for the
/// first letter.
#[component]
fn PromptLine(elapsed: Signal<f64>) -> impl IntoView {
    let typed = Memo::new(move |_| typed_at(elapsed.get()));
    let is_caret_shown = Memo::new(move |_| is_caret_shown_at(elapsed.get()));
    view! {
        <div class="bg-foreground/[0.06] flex gap-2 rounded-md px-2.5 py-1.5">
            <span class="text-muted-foreground select-none">">"</span>
            <span class="min-w-0 whitespace-pre-wrap">
                {typed} <Show when=move || is_caret_shown.get()>
                    <span class="bg-foreground/70 ms-px inline-block h-[1.1em] w-[0.55em] translate-y-[0.2em]"></span>
                </Show>
            </span>
        </div>
    }
}

#[component]
fn CallLine(
    done_at: f64,
    label: &'static str,
    detail: &'static str,
    elapsed: Signal<f64>,
) -> impl IntoView {
    let is_done = Memo::new(move |_| elapsed.get() >= done_at);
    let row = cn(&["mt-3 flex gap-2", LINE_IN]);
    view! {
        <div class=row>
            <span class=move || call_dot_class_of(is_done.get())></span>
            <span class="min-w-0 break-all whitespace-pre-wrap">
                <span class="font-medium">{label}</span>
                <span class="text-muted-foreground">{format!(" {detail}")}</span>
            </span>
        </div>
    }
}

#[component]
fn OutputLine(text: &'static str, tone: OutputTone, is_first: bool) -> impl IntoView {
    let mut gutter = " ";
    if is_first {
        gutter = "⎿";
    }
    let row = cn(&["flex gap-2 ps-3.5", LINE_IN]);
    let line = cn(&["min-w-0 break-all whitespace-pre-wrap", tone_class_of(tone)]);
    view! {
        <div class=row>
            <span class="text-muted-foreground w-[1ch] shrink-0 select-none">{gutter}</span>
            <span class=line>{text}</span>
        </div>
    }
}

#[component]
fn ReplyLine(text: &'static str) -> impl IntoView {
    let row = cn(&["mt-3 flex gap-2", LINE_IN]);
    view! {
        <div class=row>
            <span class="bg-foreground mt-[0.45em] size-1.5 shrink-0 rounded-full"></span>
            <span class="min-w-0 font-sans whitespace-pre-wrap">{text}</span>
        </div>
    }
}

fn session_row_of(line: &'static SessionLine, elapsed: Signal<f64>) -> AnyView {
    match *line {
        SessionLine::Call {
            done_at,
            label,
            detail,
            ..
        } => view! { <CallLine done_at label detail elapsed /> }.into_any(),
        SessionLine::Output {
            text,
            tone,
            is_first,
            ..
        } => view! { <OutputLine text tone is_first /> }.into_any(),
        SessionLine::Reply { text, .. } => view! { <ReplyLine text /> }.into_any(),
    }
}

/// How many lines have started: the script lists them in order.
fn shown_count_at(elapsed: f64) -> usize {
    let shown = SESSION.iter().filter(|line| elapsed >= line.at());
    shown.count()
}

#[component]
pub fn SessionPane(elapsed: Signal<f64>) -> impl IntoView {
    let shown_count = Memo::new(move |_| shown_count_at(elapsed.get()));
    view! {
        <div
            aria-hidden="true"
            class="flex h-full min-h-0 flex-col justify-end overflow-hidden [mask-image:linear-gradient(to_bottom,transparent,black_18%)] px-4 pt-4 pb-4 font-mono text-[12.5px] leading-5"
        >
            <div class="flex flex-col">
                <PromptLine elapsed=elapsed />
                <For each=move || 0..shown_count.get() key=|index| *index let:index>
                    {session_row_of(&SESSION[index], elapsed)}
                </For>
            </div>
        </div>
    }
}
