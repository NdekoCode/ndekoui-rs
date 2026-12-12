use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::{start_interval, start_timeout};
use ndekoui_leptos::icons::{CheckIcon, DownloadIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn announcement_of(status: DownloadStatus) -> Option<&'static str> {
    match status {
        DownloadStatus::Idle => None,
        DownloadStatus::Downloading => Some("Downloading the report"),
        DownloadStatus::Done => Some("Report downloaded"),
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
pub fn Button61() -> impl IntoView {
    let status = RwSignal::new(DownloadStatus::Idle);
    let progress = RwSignal::new(0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let label_variants = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let downloading = Memo::new(move |_| status.get() == DownloadStatus::Downloading);
    let done = Memo::new(move |_| status.get() == DownloadStatus::Done);
    let has_reached_end = Memo::new(move |_| progress.get() == COMPLETE);
    let is_done = Signal::from(done);
    let is_busy = Signal::derive(move || status.get() != DownloadStatus::Idle);
    let current_status = Signal::from(status);
    let current_progress = Signal::from(progress);
    let icon_swap = use_swap(is_done, |is_done: &bool| *is_done);
    let label_swap = use_swap(current_status, |status: &DownloadStatus| *status);
    Effect::new(move |_| {
        if !downloading.get() {
            return;
        }
        let step = move || {
            progress.update(|current| {
                let next = next_progress_of(*current);
                *current = next;
            });
        };
        let interval = start_interval(step, STEP_MS);
        on_cleanup(move || interval.clear());
    });
    Effect::new(move |_| {
        let is_downloading = downloading.get();
        let is_at_end = has_reached_end.get();
        if !is_downloading {
            return;
        }
        if !is_at_end {
            return;
        }
        let timeout = start_timeout(move || status.set(DownloadStatus::Done), SETTLE_MS);
        on_cleanup(move || timeout.clear());
    });
    Effect::new(move |_| {
        if !done.get() {
            return;
        }
        let reset = move || {
            progress.set(0);
            status.set(DownloadStatus::Idle);
        };
        let timeout = start_timeout(reset, DONE_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    let start_download = move |_event: ev::MouseEvent| {
        progress.set(0);
        status.set(DownloadStatus::Downloading);
    };
    let busy = move || downloading.get().to_string();
    let fill_style = move || fill_style_of(status.get(), progress.get());
    let announcement = move || announcement_of(status.get());
    view! {
        <Button
            variant=ButtonVariant::Outline
            on_click=start_download
            disabled=is_busy
            focusable_when_disabled=true
            attr:aria-busy=busy
            class="isolate overflow-hidden data-disabled:opacity-100"
        >
            <span aria-hidden="true" class=FILL style=fill_style></span>
            <span class="relative flex">
                <For each=move || icon_swap.rows() key=|row| row.key let:row>
                    <SwapIcon is_done=row.item presence=row.presence motion=icon_variants />
                </For>
            </span>
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span content_class="relative flex">
                <For each=move || label_swap.rows() key=|row| row.key let:row>
                    <SwapLabel
                        status=row.item
                        progress=current_progress
                        presence=row.presence
                        motion=label_variants
                    />
                </For>
            </AnimatedSize>
        </Button>
        <span class="sr-only" role="status">
            {announcement}
        </span>
    }
}

/// The icon of the swap: a check once done, else the download arrow.
#[component]
fn SwapIcon(is_done: bool, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let icon = move || {
        if is_done {
            return view! { <CheckIcon /> }.into_any();
        }
        view! { <DownloadIcon class="opacity-60" /> }.into_any()
    };
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {icon}
        </span>
    }
}

/// One label of the swap. The downloading one counts the progress.
#[component]
fn SwapLabel(
    status: DownloadStatus,
    progress: Signal<i32>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = move || match status {
        DownloadStatus::Downloading => {
            let percent = move || percent_of(progress.get());
            view! {
                "Downloading"
                <span class=PERCENT>{percent}</span>
            }
            .into_any()
        }
        DownloadStatus::Done => "Downloaded".into_any(),
        DownloadStatus::Idle => "Download report".into_any(),
    };
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}
