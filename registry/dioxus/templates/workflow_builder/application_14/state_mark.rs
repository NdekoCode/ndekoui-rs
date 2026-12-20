use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, HandIcon, LoaderCircleIcon,
};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::use_prefers_reduced_motion;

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
fn status_key_of(status: StepStatus) -> &'static str {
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

/// Waits two of the page's frames, so the start is drawn before the turn.
async fn turn_after_drawn(mut is_turned: Signal<bool>) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    is_turned.set(true);
}

/// The mark turns once when a step starts, then holds still: nothing keeps spinning while a step
/// only waits to end.
#[component]
fn TurningMark() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_turned = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        spawn(turn_after_drawn(is_turned));
    });
    if should_reduce_motion() {
        return rsx! {
            LoaderCircleIcon { class: TURNING_GLYPH }
        };
    }
    let style = turn_style_of(is_turned());
    rsx! {
        span { style, class: "inline-flex",
            LoaderCircleIcon { class: TURNING_GLYPH }
        }
    }
}

#[component]
fn StatusGlyph(status: StepStatus) -> Element {
    match status {
        StepStatus::Running | StepStatus::Retrying => rsx! {
            TurningMark {}
        },
        StepStatus::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
        StepStatus::Waiting => rsx! {
            HandIcon { class: "text-warning-foreground size-4" }
        },
        StepStatus::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        StepStatus::Denied => rsx! {
            CircleXIcon { class: "text-muted-foreground size-4" }
        },
        StepStatus::Skipped => rsx! {
            CircleDashedIcon { class: "text-muted-foreground size-4" }
        },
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

/// Drawn for the eye only: the button of the step says the same state in words.
#[component]
pub fn StateMark(step_run: Option<StepRun>) -> Element {
    let Some(step_run) = step_run else {
        return rsx! {};
    };
    let caption = caption_of(&step_run);
    let status = step_run.status;
    let swap_key = status_key_of(status);
    rsx! {
        span { "aria-hidden": "true", class: "flex shrink-0 items-center gap-1",
            if let Some(caption) = caption {
                span { class: "text-muted-foreground text-[11px] leading-4 tabular-nums",
                    "{caption}"
                }
            }
            Swap { swap_key, class: "size-4",
                StatusGlyph { status }
            }
        }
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
