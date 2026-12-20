use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    CallStatus, RunSnapshot, RunStatus, format_duration, format_tokens,
};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::agent_parts::CostFigure;
use super::data::{BRAND_NAME, RUN_ID, RUN_NOTE, RUN_TITLE};
use super::model::{is_run_live, run_now_of};

/// Every status, in the order the words are listed.
const STATUS_ORDER: [RunStatus; 6] = [
    RunStatus::Idle,
    RunStatus::Running,
    RunStatus::Waiting,
    RunStatus::Done,
    RunStatus::Failed,
    RunStatus::Cancelled,
];

const CLOCK_MS: u64 = 250;

/// The slim bar takes over once the page has scrolled this far.
const CONDENSE_AFTER_PX: u32 = 48;

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

const SLIM: &str = "bg-card hairline-b border-border absolute inset-x-0 top-0 transition-[translate,opacity] duration-200 ease-(--ease-out-strong)";

/// What the observer calls with the entries it reports.
type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Ready",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn status_dot_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "bg-muted-foreground/45",
        RunStatus::Running => "bg-info",
        RunStatus::Waiting => "bg-warning",
        RunStatus::Done => "bg-success",
        RunStatus::Failed => "bg-destructive",
        RunStatus::Cancelled => "bg-muted-foreground/45",
    }
}

fn slim_tone_of(is_condensed: bool) -> &'static str {
    if is_condensed {
        return "translate-y-0 opacity-100";
    }
    "-translate-y-full opacity-0"
}

fn elapsed_text_of(run: &RunSnapshot, now: f64) -> String {
    let Some(started_at) = run.started_at else {
        return "0.0s".to_string();
    };
    let end = run.ended_at.unwrap_or_else(|| run_now_of(run, now));
    let since = end - started_at;
    let elapsed = since.max(0.0);
    format_duration(elapsed)
}

fn calls_done_of(run: &RunSnapshot) -> usize {
    let done = run
        .calls
        .iter()
        .filter(|call| call.status == CallStatus::Done);
    done.count()
}

fn calls_word_of(run: &RunSnapshot) -> String {
    let count = run.calls.len();
    count_of(count, "call", None)
}

fn tokens_of(run: &RunSnapshot) -> String {
    let tokens = run.usage.input_tokens + run.usage.output_tokens;
    format_tokens(tokens)
}

/// The only text that ticks: the time the run has taken, which stops with
/// the run.
#[component]
fn RunElapsed(#[prop(into)] run: Signal<RunSnapshot>) -> impl IntoView {
    let is_live = Signal::derive(move || run.with(is_run_live));
    let now = use_now(CLOCK_MS, is_live);
    let text = move || run.with(|run| elapsed_text_of(run, now.get()));
    view! { <span class="tabular-nums">{text}</span> }
}

#[component]
fn StatusPill(#[prop(into)] status: Signal<RunStatus>) -> impl IntoView {
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let dot_class = move || cn(&[DOT, status_dot_of(status.get())]);
    view! {
        <span class="bg-foreground/[0.05] flex h-7 items-center gap-2 rounded-full px-3 text-xs">
            <span aria-hidden="true" class=dot_class></span>
            <WordRoll text=word labels=status_words() />
        </span>
    }
}

#[component]
fn Figure(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex min-w-0 flex-col gap-0.5">
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="text-lg leading-7 font-semibold tabular-nums">{children()}</dd>
        </div>
    }
}

/// What the page header becomes once it scrolls away: one line that stays
/// in view, drawn over the content with no change of layout.
#[component]
pub fn SlimBar(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] is_condensed: Signal<bool>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
) -> impl IntoView {
    let status = Memo::new(move |_| run.with(|run| run.status));
    let cost = Signal::derive(move || run.with(|run| run.usage.cost_usd));
    let is_inert = move || !is_condensed.get();
    let bar_class = move || cn(&[SLIM, slim_tone_of(is_condensed.get())]);
    let dot_class = move || cn(&[DOT, status_dot_of(status.get())]);
    view! {
        <div class="sticky top-0 z-10 h-0">
            <div inert=is_inert class=bar_class>
                <div class="mx-auto flex h-12 w-full max-w-[90rem] items-center gap-3 px-3 @xl:px-5">
                    <span aria-hidden="true" class=dot_class></span>
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{RUN_TITLE}</span>
                    <Show when=move || is_condensed.get()>
                        <span class="text-muted-foreground hidden items-center gap-1.5 text-xs @md:flex">
                            <RunElapsed run=run />
                            <span aria-hidden="true">"·"</span>
                            <CostFigure usd=cost />
                        </span>
                    </Show>
                    <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                </div>
            </div>
        </div>
    }
}

/// Whether the sentinel has left the scroller, none without an entry.
fn is_past_of(entries: &Array) -> Option<bool> {
    let first = entries.get(0);
    let entry = first.dyn_into::<IntersectionObserverEntry>().ok()?;
    let is_in_view = entry.is_intersecting();
    Some(!is_in_view)
}

/// Follows the sentinel through the scroller. Dropping it stops watching.
struct CondenseWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl CondenseWatch {
    fn start(scroller: &Element, sentinel: &Element, is_condensed: RwSignal<bool>) -> Option<Self> {
        let on_entries =
            EntriesCallback::new(move |entries: Array, _observer: IntersectionObserver| {
                let Some(next) = is_past_of(&entries) else {
                    return;
                };
                is_condensed.try_set(next);
            });
        let options = IntersectionObserverInit::new();
        options.set_root(Some(scroller));
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        observer.observe(sentinel);
        let watch = Self {
            observer,
            _on_entries: on_entries,
        };
        Some(watch)
    }
}

impl Drop for CondenseWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Tells when the page has scrolled past the header: a sentinel near its
/// top leaves the scroller, so nothing listens to scrolling. Hand the
/// sentinel to `PageHeader`.
pub fn use_condensed_header(scroller: NodeRef<Div>) -> (NodeRef<Span>, Signal<bool>) {
    let sentinel = NodeRef::<Span>::new();
    let is_condensed = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<CondenseWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(frame) = scroller.get() else {
            return;
        };
        let Some(mark) = sentinel.get() else {
            return;
        };
        let started = CondenseWatch::start(&frame, &mark, is_condensed);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    (sentinel, is_condensed.into())
}

#[component]
pub fn PageHeader(
    #[prop(into)] run: Signal<RunSnapshot>,
    sentinel: NodeRef<Span>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
) -> impl IntoView {
    let status = Memo::new(move |_| run.with(|run| run.status));
    let cost = Signal::derive(move || run.with(|run| run.usage.cost_usd));
    let tokens = move || run.with(tokens_of);
    let calls_done = move || run.with(calls_done_of);
    let calls_word = move || run.with(calls_word_of);
    let sentinel_style = format!("top:{CONDENSE_AFTER_PX}px");
    view! {
        <header class="relative flex flex-col gap-5 pt-5 @3xl:pt-8">
            <span
                node_ref=sentinel
                aria-hidden="true"
                style=sentinel_style
                class="pointer-events-none absolute h-px w-full"
            ></span>
            <div class="flex flex-wrap items-start justify-between gap-x-4 gap-y-3">
                <div class="flex min-w-0 flex-col gap-1.5">
                    <p class="text-muted-foreground flex items-center gap-2 text-xs">
                        <CompanyMark seed=BRAND_NAME size=CompanyMarkSize::Sm />
                        {BRAND_NAME}
                        <span aria-hidden="true">"/"</span>
                        "Agent operations"
                    </p>
                    <h1 class="text-xl font-semibold text-balance @3xl:text-2xl">{RUN_TITLE}</h1>
                    <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                        <span class="font-mono">{RUN_ID}</span>
                        <span>{RUN_NOTE}</span>
                        <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                    </p>
                </div>
                <div class="flex items-center gap-2">
                    <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                    <StatusPill status=status />
                </div>
            </div>
            <dl class="grid grid-cols-2 gap-x-6 gap-y-3 @xl:grid-cols-4">
                <Figure label="Elapsed">
                    <RunElapsed run=run />
                </Figure>
                <Figure label="Spent">
                    <CostFigure usd=cost />
                </Figure>
                <Figure label="Tokens">{tokens}</Figure>
                <Figure label="Calls">{calls_done}" of "{calls_word}</Figure>
            </dl>
        </header>
    }
}
