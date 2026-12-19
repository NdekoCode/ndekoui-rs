use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, CircleXIcon, LoaderIcon, XIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{SAMPLES, Sample};
use super::session::{BuilderState, PublishStatus, SampleStatus, can_publish, changes_of};

const CHECK_PATH: &str = "M5 10.4 8.6 14 15 6.6";

/// `EASE_OUT_STRONG`, as CSS writes it.
const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// `SETTLE`: how long the mark takes to settle, in milliseconds.
const SETTLE_MS: u64 = 300;

/// `DRAW`: how long the check takes to draw, then how long it waits first,
/// in milliseconds.
const DRAW_MS: u64 = 500;
const DRAW_DELAY_MS: u64 = 120;

const SAMPLE_WORD: &str = "shrink-0 text-xs leading-5 transition-colors duration-200";

const FAILED_NOTE: &str = "bg-destructive/10 rounded-lg p-3 text-[13px] leading-relaxed";

const CHANGE_DOT: &str = "bg-foreground/30 mt-2 size-1 shrink-0 rounded-full";

const LIVE_TITLE: &str = "text-lg leading-tight font-semibold";

/// Where the live mark stands in its entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Moving,
    Done,
}

/// The mark's look: it settles from a touch larger, or only fades in with
/// reduced motion.
fn mark_style_of(phase: Phase, should_reduce_motion: bool) -> String {
    match (phase, should_reduce_motion) {
        (Phase::Waiting, false) => String::from("opacity:0;transform:scale(1.04)"),
        (Phase::Waiting, true) => String::from("opacity:0;transform:none"),
        (Phase::Moving, _) => format!(
            "opacity:1;transform:none;transition:opacity {SETTLE_MS}ms {EASE_OUT_STRONG}, \
             transform {SETTLE_MS}ms {EASE_OUT_STRONG}"
        ),
        (Phase::Done, _) => String::from("opacity:1;transform:none"),
    }
}

/// The check's dashes, as motion writes `pathLength`: drawn from the start
/// with reduced motion.
fn dash_array_of(phase: Phase, should_reduce_motion: bool) -> &'static str {
    let is_waiting = phase == Phase::Waiting;
    let is_undrawn = is_waiting && !should_reduce_motion;
    if is_undrawn {
        return "0 1";
    }
    "1 1"
}

/// The transition that draws the check, while it draws.
fn stroke_style_of(phase: Phase, should_reduce_motion: bool) -> Option<String> {
    let is_moving = phase == Phase::Moving;
    let draws = is_moving && !should_reduce_motion;
    if !draws {
        return None;
    }
    let transition =
        format!("transition:stroke-dasharray {DRAW_MS}ms {EASE_OUT_STRONG} {DRAW_DELAY_MS}ms");
    Some(transition)
}

fn sample_word_of(status: SampleStatus) -> &'static str {
    match status {
        SampleStatus::Queued => "Queued",
        SampleStatus::Running => "Running",
        SampleStatus::Pass => "Passed",
        SampleStatus::Fail => "Failed",
    }
}

fn sample_tone_of(status: SampleStatus) -> &'static str {
    match status {
        SampleStatus::Queued => "text-muted-foreground",
        SampleStatus::Running => "text-muted-foreground",
        SampleStatus::Pass => "text-success-foreground",
        SampleStatus::Fail => "text-destructive-ink",
    }
}

/// The key a sample's mark and word swap on.
fn sample_key_of(status: SampleStatus) -> &'static str {
    match status {
        SampleStatus::Queued => "queued",
        SampleStatus::Running => "running",
        SampleStatus::Pass => "pass",
        SampleStatus::Fail => "fail",
    }
}

fn publish_state_of(publish: PublishStatus) -> MorphState {
    match publish {
        PublishStatus::Idle => MorphState::Idle,
        PublishStatus::Pending => MorphState::Busy,
        PublishStatus::Failed => MorphState::Idle,
        PublishStatus::Done => MorphState::Done,
    }
}

fn idle_label_of(publish: PublishStatus, version: u32) -> String {
    if publish == PublishStatus::Failed {
        return String::from("Retry");
    }
    format!("Publish version {version}")
}

fn publish_labels_of(publish: PublishStatus, next_version: u32) -> MorphLabels {
    let idle = idle_label_of(publish, next_version);
    MorphLabels::new(idle, "Publishing", "Published")
}

fn sample_glyph_of(status: SampleStatus) -> Element {
    match status {
        SampleStatus::Queued => rsx! {
            span { class: "bg-muted-foreground/40 m-auto size-1.5 rounded-full" }
        },
        SampleStatus::Running => rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        SampleStatus::Pass => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        SampleStatus::Fail => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
    }
}

#[component]
fn SampleMark(status: SampleStatus) -> Element {
    rsx! {
        Swap { swap_key: sample_key_of(status), class: "size-4 shrink-0", {sample_glyph_of(status)} }
    }
}

#[component]
fn SampleRow(sample: Sample, status: SampleStatus) -> Element {
    let has_failed = status == SampleStatus::Fail;
    let word_class = cn(&[SAMPLE_WORD, sample_tone_of(status)]);
    let word = sample_word_of(status);

    rsx! {
        li { class: "flex items-start gap-2.5 py-1.5",
            span { class: "flex h-5 items-center",
                SampleMark { status }
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "text-[13px] leading-5", "{sample.prompt}" }
                Fold { open: has_failed,
                    p { class: "text-destructive-ink text-xs", "{sample.failure}" }
                }
            }
            span { class: word_class,
                Swap { swap_key: sample_key_of(status), "{word}" }
            }
        }
    }
}

/// A check that settles in and draws itself once the version is live.
#[component]
fn LiveMark() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let phase = use_signal(|| Phase::Waiting);
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let Some(mounted) = element() else {
            return;
        };
        let is_waiting = *phase.peek() == Phase::Waiting;
        if !is_waiting {
            return;
        }
        let mut phase = phase;
        spawn(async move {
            // Reading the element makes the page compute its waiting look,
            // so its next look moves from it.
            let _ = mounted.get_client_rect().await;
            phase.set(Phase::Moving);
            let moves_ms = DRAW_DELAY_MS + DRAW_MS;
            timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
        });
    });
    let reduce = should_reduce_motion();
    let current = phase();
    let mark_style = mark_style_of(current, reduce);
    let dash_array = dash_array_of(current, reduce);
    let stroke_style = stroke_style_of(current, reduce);

    rsx! {
        span {
            "aria-hidden": "true",
            style: mark_style,
            class: "bg-success/10 text-success-foreground flex size-10 items-center justify-center rounded-full",
            onmounted: move |event| element.set(Some(event.data())),
            svg { "viewBox": "0 0 20 20", class: "size-5",
                path {
                    "d": CHECK_PATH,
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "pathLength": "1",
                    "stroke-dashoffset": "0",
                    "stroke-dasharray": dash_array,
                    style: stroke_style,
                }
            }
        }
    }
}

/// What the sheet shows once the version is live.
#[component]
fn LiveNote(title_id: String, live_version: u32, on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-3",
            LiveMark {}
            div { class: "flex flex-col gap-1",
                h2 { id: title_id, class: LIVE_TITLE, "Version {live_version} is live" }
                p { class: "text-muted-foreground text-[13px]",
                    "Every new conversation uses it. The version before it is kept for a rollback."
                }
            }
            Button {
                r#type: "button",
                "data-review-first": "true",
                onclick: move |_| on_close.call(()),
                class: "self-end",
                "Done"
            }
        }
    }
}

/// What changed, how the sample prompts did, and the button that
/// publishes.
#[component]
fn DraftReview(
    title_id: String,
    state: BuilderState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_publish: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let live_version = state.live_version;
    let next_version = live_version + 1;
    let changes = changes_of(&state);
    let has_no_changes = changes.is_empty();
    let is_pending = state.publish == PublishStatus::Pending;
    let has_failed = state.publish == PublishStatus::Failed;
    let cannot_publish = !can_publish(&state);
    let morph_state = publish_state_of(state.publish);
    let labels = publish_labels_of(state.publish, next_version);
    let is_publish_pressed = pressed == Some("publish");
    let publish_class = pressed_solid_of(is_publish_pressed);
    let rows = SAMPLES.iter().zip(state.samples);

    rsx! {
        div { class: "flex flex-col gap-1.5 pe-8",
            h2 { id: title_id, class: LIVE_TITLE, "Publish version {next_version}" }
            p { class: "text-muted-foreground text-[13px]",
                "Version {live_version} keeps answering until this one is live."
            }
        }

        div { class: "flex flex-col gap-1.5",
            h3 { class: "text-muted-foreground text-xs", "Changed since version {live_version}" }
            if has_no_changes {
                p { class: "text-[13px]", "Nothing changed, so there is nothing to publish" }
            }
            ul { class: "flex flex-col gap-1",
                for change in changes {
                    li { key: "{change}", class: "flex gap-2 text-[13px]",
                        span { "aria-hidden": "true", class: CHANGE_DOT }
                        "{change}"
                    }
                }
            }
        }

        div { class: "flex flex-col gap-1",
            h3 { class: "text-muted-foreground text-xs", "Sample prompts" }
            ul { class: "flex flex-col",
                for (sample, status) in rows {
                    SampleRow { key: "{sample.prompt}", sample: *sample, status }
                }
            }
        }

        div { "aria-live": "polite",
            Fold { open: has_failed,
                p { class: FAILED_NOTE,
                    span { class: "text-destructive-ink font-medium", "Publishing failed." }
                    " The service did not answer in time. Version {live_version} is still live and nothing changed."
                }
            }
        }

        div { class: "flex flex-col-reverse gap-2 @sm:flex-row @sm:justify-end",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                disabled: is_pending,
                onclick: move |_| on_close.call(()),
                "Cancel"
            }
            MorphButton {
                r#type: "button",
                "data-review-first": "true",
                state: morph_state,
                labels,
                disabled: cannot_publish,
                onclick: move |_| on_publish.call(()),
                class: publish_class,
            }
        }
    }
}

/// Drawn inside the block, so the demonstration never opens a layer over
/// the rest of the page.
#[component]
pub fn ReviewPanel(
    state: BuilderState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_publish: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let is_open = state.is_review_open;
    let is_live = state.publish == PublishStatus::Done;
    let is_pending = state.publish == PublishStatus::Pending;
    let live_version = state.live_version;

    rsx! {
        InlineSheet {
            labelled_by,
            close_label: "Close the review",
            side: InlineSheetSide::Center,
            closer: InlineSheetCloser::None,
            is_open,
            panel_class: "text-card-foreground p-6",
            on_close,
            AnimatedSize { content_class: "flex flex-col gap-4",
                if is_live {
                    LiveNote {
                        title_id: title_id.clone(),
                        live_version,
                        on_close,
                    }
                }
                if !is_live {
                    DraftReview {
                        title_id: title_id.clone(),
                        state: state.clone(),
                        pressed,
                        on_publish,
                        on_close,
                    }
                }
            }
            if !is_live {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close",
                    disabled: is_pending,
                    onclick: move |_| on_close.call(()),
                    class: "text-muted-foreground absolute top-3 right-3",
                    XIcon {}
                }
            }
        }
    }
}
