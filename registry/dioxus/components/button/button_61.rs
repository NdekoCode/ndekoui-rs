use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, DownloadIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

/// Where the download stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DownloadStatus {
    Idle,
    Downloading,
    Done,
}

const PROGRESS_STEPS: [i32; 11] = [6, 14, 27, 38, 46, 59, 71, 80, 88, 96, 100];

const COMPLETE: i32 = 100;

const STEP_MS: u64 = 180;

const SETTLE_MS: u64 = 220;

const DONE_RESET_MS: u64 = 2200;

const FILL: &str = "bg-primary/12 pointer-events-none absolute inset-0 -z-10 transition-[translate,opacity] duration-180 ease-linear";

const PERCENT: &str = "ms-1 inline-block w-[4ch] text-end tabular-nums";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn next_progress_of(progress: i32) -> i32 {
    let next_step = PROGRESS_STEPS.into_iter().find(|step| *step > progress);
    let Some(next_step) = next_step else {
        return COMPLETE;
    };
    next_step
}

fn announcement_of(status: DownloadStatus) -> &'static str {
    match status {
        DownloadStatus::Idle => "",
        DownloadStatus::Downloading => "Downloading the report",
        DownloadStatus::Done => "Report downloaded",
    }
}

fn fill_style_of(status: DownloadStatus, progress: i32) -> String {
    let offset = progress - COMPLETE;
    let is_downloading = status == DownloadStatus::Downloading;
    let opacity = u8::from(is_downloading);
    format!("translate:{offset}% 0;opacity:{opacity}")
}

fn percent_of(progress: i32) -> String {
    format!("{progress}%")
}

/// A download button that fills from the left as the report downloads,
/// counting its progress in the label.
#[component]
pub fn Button61() -> Element {
    let mut status = use_signal(|| DownloadStatus::Idle);
    let mut progress = use_signal(|| 0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let label_variants = label_variants_of(should_reduce_motion());
    let current_status = status();
    let current_progress = progress();
    let is_downloading = current_status == DownloadStatus::Downloading;
    let is_done = current_status == DownloadStatus::Done;
    let is_busy = current_status != DownloadStatus::Idle;
    let icon_swap = use_swap(&is_done, |is_done: &bool| *is_done);
    let icon_rows = icon_swap.rows();
    let label_swap = use_swap(&current_status, |status: &DownloadStatus| *status);
    let label_rows = label_swap.rows();
    use_cleanup_effect(move || {
        let is_downloading = status() == DownloadStatus::Downloading;
        if !is_downloading {
            return;
        }
        let step = move || {
            let current = *progress.peek();
            let next = next_progress_of(current);
            progress.set(next);
        };
        let interval = start_interval(step, STEP_MS);
        on_cleanup(move || interval.clear());
    });
    use_cleanup_effect(move || {
        let is_downloading = status() == DownloadStatus::Downloading;
        let is_at_end = progress() == COMPLETE;
        if !is_downloading {
            return;
        }
        if !is_at_end {
            return;
        }
        let timeout = start_timeout(move || status.set(DownloadStatus::Done), SETTLE_MS);
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(move || {
        let is_done = status() == DownloadStatus::Done;
        if !is_done {
            return;
        }
        let reset = move || {
            progress.set(0);
            status.set(DownloadStatus::Idle);
        };
        let timeout = start_timeout(reset, DONE_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let start_download = move |_| {
        progress.set(0);
        status.set(DownloadStatus::Downloading);
    };
    let fill_style = fill_style_of(current_status, current_progress);
    let announcement = announcement_of(current_status);
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: start_download,
            disabled: is_busy,
            focusable_when_disabled: true,
            aria_busy: "{is_downloading}",
            class: "isolate overflow-hidden data-disabled:opacity-100",
            span { "aria-hidden": "true", class: FILL, style: fill_style }
            span { class: "relative flex",
                for row in icon_rows {
                    SwapIcon {
                        key: "{row.key}",
                        is_done: row.item,
                        presence: row.presence,
                        motion: icon_variants,
                    }
                }
            }
            AnimatedSize {
                axis: SizeAxis::Width,
                r#as: AnimatedSizeAs::Span,
                content_class: "relative flex",
                for row in label_rows {
                    SwapLabel {
                        key: "{row.key:?}",
                        status: row.item,
                        progress: current_progress,
                        presence: row.presence,
                        motion: label_variants,
                    }
                }
            }
        }
        span { class: "sr-only", role: "status", "{announcement}" }
    }
}

/// The icon of the swap: a check once done, else the download arrow.
#[component]
fn SwapIcon(is_done: bool, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_done {
                CheckIcon {}
            } else {
                DownloadIcon { class: "opacity-60" }
            }
        }
    }
}

/// One label of the swap. The downloading one counts the progress.
#[component]
fn SwapLabel(
    status: DownloadStatus,
    progress: i32,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let percent = percent_of(progress);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            match status {
                DownloadStatus::Downloading => rsx! {
                    "Downloading"
                    span { class: PERCENT, "{percent}" }
                },
                DownloadStatus::Done => rsx! { "Downloaded" },
                DownloadStatus::Idle => rsx! { "Download report" },
            }
        }
    }
}
