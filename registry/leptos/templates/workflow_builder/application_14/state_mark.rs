use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, HandIcon, LoaderCircleIcon,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::format_duration;
use crate::components::ui::chat_motion::Swap;

use super::run::{StepRun, StepStatus};

const TURNING_GLYPH: &str = "text-primary-ink size-4";

/// Where the mark starts, as motion writes `rotate: 0` before it plays.
const TURN_START: &str = "transform:none";

/// One turn in 0.8s along `EASE_IN_OUT_STRONG`.
const ONE_TURN: &str =
    "transform:rotate(360deg);transition:transform 0.8s cubic-bezier(0.77, 0, 0.175, 1)";

/// `STATUS_WORD[status]`.
fn status_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "running",
        StepStatus::Retrying => "trying again",
        StepStatus::Failed => "failed",
        StepStatus::Waiting => "waiting for you",
        StepStatus::Done => "done",
        StepStatus::Denied => "denied by you",
        StepStatus::Skipped => "skipped",
    }
}

/// The status as ndekoui writes it, the key the glyph swaps on.
fn status_key_of(status: Option<StepStatus>) -> &'static str {
    let Some(status) = status else {
        return "";
    };
    match status {
        StepStatus::Running => "running",
        StepStatus::Retrying => "retrying",
        StepStatus::Failed => "failed",
        StepStatus::Waiting => "waiting",
        StepStatus::Done => "done",
        StepStatus::Denied => "denied",
        StepStatus::Skipped => "skipped",
    }
}

fn turn_style_of(is_turned: bool) -> &'static str {
    if is_turned {
        return ONE_TURN;
    }
    TURN_START
}

/// The mark turns once when a step starts, then holds still: nothing keeps spinning while a step
/// only waits to end.
#[component]
fn TurningMark() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_turned = RwSignal::new(false);
    // Effects run after mount, and never on the server. The second frame lets the page draw the
    // start before the turn.
    Effect::new(move |_| {
        request_animation_frame(move || {
            request_animation_frame(move || is_turned.set(true));
        });
    });
    let style = move || turn_style_of(is_turned.get());
    move || {
        if should_reduce_motion.get() {
            return view! { <LoaderCircleIcon class=TURNING_GLYPH /> }.into_any();
        }
        view! {
            <span style=style class="inline-flex">
                <LoaderCircleIcon class=TURNING_GLYPH />
            </span>
        }
        .into_any()
    }
}

fn glyph_view_of(status: Option<StepStatus>) -> AnyView {
    let Some(status) = status else {
        return ().into_any();
    };
    match status {
        StepStatus::Running | StepStatus::Retrying => view! { <TurningMark /> }.into_any(),
        StepStatus::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
        StepStatus::Waiting => {
            view! { <HandIcon class="text-warning-foreground size-4" /> }.into_any()
        }
        StepStatus::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        StepStatus::Denied => {
            view! { <CircleXIcon class="text-muted-foreground size-4" /> }.into_any()
        }
        StepStatus::Skipped => {
            view! { <CircleDashedIcon class="text-muted-foreground size-4" /> }.into_any()
        }
    }
}

/// A step that is done shows how long it took, one that was left out says so.
fn caption_of(step_run: &StepRun) -> Option<String> {
    if step_run.status == StepStatus::Skipped {
        return Some("Skipped".to_string());
    }
    let is_done = step_run.status == StepStatus::Done;
    let has_duration = is_done && step_run.ms > 0.0;
    if has_duration {
        let duration = format_duration(step_run.ms);
        return Some(duration);
    }
    None
}

fn shown_caption_of(step_run: &Option<StepRun>) -> Option<String> {
    let step_run = step_run.as_ref()?;
    caption_of(step_run)
}

fn status_of(step_run: &Option<StepRun>) -> Option<StepStatus> {
    let step_run = step_run.as_ref()?;
    Some(step_run.status)
}

fn caption_view_of(caption: Option<String>) -> Option<AnyView> {
    let caption = caption?;
    let view = view! {
        <span class="text-muted-foreground text-[11px] leading-4 tabular-nums">{caption}</span>
    };
    Some(view.into_any())
}

/// Drawn for the eye only: the button of the step says the same state in words.
#[component]
pub fn StateMark(#[prop(into)] step_run: Signal<Option<StepRun>>) -> impl IntoView {
    let has_run = Memo::new(move |_| step_run.with(Option::is_some));
    let status = Memo::new(move |_| step_run.with(status_of));
    let caption = Memo::new(move |_| step_run.with(shown_caption_of));
    let swap_key = Signal::derive(move || status_key_of(status.get()).to_string());
    move || {
        if !has_run.get() {
            return ().into_any();
        }
        view! {
            <span aria-hidden="true" class="flex shrink-0 items-center gap-1">
                {move || caption_view_of(caption.get())}
                <Swap swap_key=swap_key class="size-4">
                    {move || glyph_view_of(status.get())}
                </Swap>
            </span>
        }
        .into_any()
    }
}

fn timed_word_of(word: &str, ms: f64) -> String {
    if ms <= 0.0 {
        return word.to_string();
    }
    let duration = format_duration(ms);
    format!("{word} in {duration}")
}

/// The state of a step in words, for its button and the inspector.
pub fn state_words_of<'a>(step_run: impl Into<Option<&'a StepRun>>) -> String {
    let Some(step_run) = step_run.into() else {
        return "not run yet".to_string();
    };
    let word = status_word_of(step_run.status);
    if step_run.status == StepStatus::Failed {
        let note = step_run.note.as_deref();
        let reason = note.unwrap_or("no answer");
        return format!("{word}: {reason}");
    }
    if step_run.status != StepStatus::Done {
        return word.to_string();
    }
    let timed = timed_word_of(word, step_run.ms);
    if let Some(note) = &step_run.note {
        return format!("{timed}. {note}");
    }
    timed
}
