use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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

/// Follows the sentinel of the page header through the block's scroller
/// and sends whether it has left it. It takes the block's autoplay mark,
/// finds the scroller as the first div of the block's frame and the
/// sentinel as the first span of a header in it, and stops at its next
/// message.
const FOLLOW_SENTINEL: &str = r#"
const mark = await dioxus.recv();
const scroller = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div > div`);
const sentinel = scroller?.querySelector("header > span");
if (!scroller || !sentinel) {
  await dioxus.recv();
  return;
}
const observer = new IntersectionObserver(
  (entries) => {
    const entry = entries[0];
    if (!entry) {
      return;
    }
    dioxus.send(!entry.isIntersecting);
  },
  { root: scroller },
);
observer.observe(sentinel);
await dioxus.recv();
observer.disconnect();
"#;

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

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so a bar in view has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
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

fn tokens_of(run: &RunSnapshot) -> String {
    let tokens = run.usage.input_tokens + run.usage.output_tokens;
    format_tokens(tokens)
}

/// The only text that ticks: the time the run has taken, which stops with
/// the run.
#[component]
fn RunElapsed(run: RunSnapshot) -> Element {
    let is_live = is_run_live(&run);
    let now = use_now(CLOCK_MS, is_live);
    let text = elapsed_text_of(&run, now());
    rsx! {
        span { class: "tabular-nums", "{text}" }
    }
}

#[component]
fn StatusPill(status: RunStatus) -> Element {
    let word = status_word_of(status);
    let dot_class = cn(&[DOT, status_dot_of(status)]);
    rsx! {
        span { class: "bg-foreground/[0.05] flex h-7 items-center gap-2 rounded-full px-3 text-xs",
            span { "aria-hidden": "true", class: dot_class }
            WordRoll { text: word, labels: status_words() }
        }
    }
}

#[component]
fn Figure(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex min-w-0 flex-col gap-0.5",
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "text-lg leading-7 font-semibold tabular-nums", {children} }
        }
    }
}

/// What the page header becomes once it scrolls away: one line that stays
/// in view, drawn over the content with no change of layout.
#[component]
pub fn SlimBar(
    run: RunSnapshot,
    is_condensed: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
) -> Element {
    let bar_class = cn(&[SLIM, slim_tone_of(is_condensed)]);
    let dot_class = cn(&[DOT, status_dot_of(run.status)]);
    let cost = run.usage.cost_usd;
    rsx! {
        div { class: "sticky top-0 z-10 h-0",
            div { inert: inert_of(!is_condensed), class: bar_class,
                div { class: "mx-auto flex h-12 w-full max-w-[90rem] items-center gap-3 px-3 @xl:px-5",
                    span { "aria-hidden": "true", class: dot_class }
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "{RUN_TITLE}"
                    }
                    if is_condensed {
                        span { class: "text-muted-foreground hidden items-center gap-1.5 text-xs @md:flex",
                            RunElapsed { run: run.clone() }
                            span { "aria-hidden": "true", "·" }
                            CostFigure { usd: cost }
                        }
                    }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay,
                        label: "Replay",
                    }
                }
            }
        }
    }
}

/// Takes each answer the script sends: whether the bar takes the header's
/// place.
async fn take_condensed(mut script: Eval, mut is_condensed: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        let Ok(next) = received else {
            return;
        };
        is_condensed.set(next);
    }
}

fn follow_sentinel(mark: String, is_condensed: Signal<bool>) -> Eval {
    let running = document::eval(FOLLOW_SENTINEL);
    let _ = running.send(mark);
    spawn(take_condensed(running, is_condensed));
    running
}

/// Tells the script to stop following the sentinel.
fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// Tells when the page has scrolled past the header: a sentinel near its
/// top leaves the scroller, so nothing listens to scrolling. It takes the
/// block's autoplay mark.
pub fn use_condensed_header(mark: Option<String>) -> Signal<bool> {
    let is_condensed = use_signal(|| false);
    let following = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&mark,), move |(mark,)| {
        stop_following(following);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_sentinel(mark, is_condensed);
        let mut kept = following;
        kept.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_following(following));
    is_condensed
}

#[component]
pub fn PageHeader(run: RunSnapshot, can_replay: bool, on_replay: EventHandler<()>) -> Element {
    let cost = run.usage.cost_usd;
    let tokens = tokens_of(&run);
    let calls_done = calls_done_of(&run);
    let calls_word = count_of(run.calls.len(), "call", None);
    let sentinel_style = format!("top:{CONDENSE_AFTER_PX}px");
    rsx! {
        header { class: "relative flex flex-col gap-5 pt-5 @3xl:pt-8",
            span {
                "aria-hidden": "true",
                style: sentinel_style,
                class: "pointer-events-none absolute h-px w-full",
            }
            div { class: "flex flex-wrap items-start justify-between gap-x-4 gap-y-3",
                div { class: "flex min-w-0 flex-col gap-1.5",
                    p { class: "text-muted-foreground flex items-center gap-2 text-xs",
                        CompanyMark { seed: BRAND_NAME, size: CompanyMarkSize::Sm }
                        "{BRAND_NAME}"
                        span { "aria-hidden": "true", "/" }
                        "Agent operations"
                    }
                    h1 { class: "text-xl font-semibold text-balance @3xl:text-2xl",
                        "{RUN_TITLE}"
                    }
                    p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                        span { class: "font-mono", "{RUN_ID}" }
                        span { "{RUN_NOTE}" }
                        Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                    }
                }
                div { class: "flex items-center gap-2",
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay,
                        label: "Replay",
                    }
                    StatusPill { status: run.status }
                }
            }
            dl { class: "grid grid-cols-2 gap-x-6 gap-y-3 @xl:grid-cols-4",
                Figure { label: "Elapsed",
                    RunElapsed { run: run.clone() }
                }
                Figure { label: "Spent",
                    CostFigure { usd: cost }
                }
                Figure { label: "Tokens", "{tokens}" }
                Figure { label: "Calls", "{calls_done} of {calls_word}" }
            }
        }
    }
}
