use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleCheckIcon, CircleXIcon, LoaderIcon, XIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn sample_glyph_of(status: SampleStatus) -> AnyView {
    match status {
        SampleStatus::Queued => {
            view! { <span class="bg-muted-foreground/40 m-auto size-1.5 rounded-full"></span> }
                .into_any()
        }
        SampleStatus::Running => {
            view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }.into_any()
        }
        SampleStatus::Pass => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        SampleStatus::Fail => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
    }
}

#[component]
fn SampleMark(#[prop(into)] status: Signal<SampleStatus>) -> impl IntoView {
    let swap_key = Signal::derive(move || sample_key_of(status.get()).to_string());
    let glyph = move || sample_glyph_of(status.get());

    view! {
        <Swap swap_key=swap_key class="size-4 shrink-0">
            {glyph}
        </Swap>
    }
}

#[component]
fn SampleRow(sample: Sample, #[prop(into)] status: Signal<SampleStatus>) -> impl IntoView {
    let has_failed = Signal::derive(move || status.get() == SampleStatus::Fail);
    let word_class = move || cn(&[SAMPLE_WORD, sample_tone_of(status.get())]);
    let swap_key = Signal::derive(move || sample_key_of(status.get()).to_string());
    let word = move || sample_word_of(status.get());

    view! {
        <li class="flex items-start gap-2.5 py-1.5">
            <span class="flex h-5 items-center">
                <SampleMark status=status />
            </span>
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="text-[13px] leading-5">{sample.prompt}</p>
                <Fold open=has_failed>
                    <p class="text-destructive-ink text-xs">{sample.failure}</p>
                </Fold>
            </div>
            <span class=word_class>
                <Swap swap_key=swap_key>{word}</Swap>
            </span>
        </li>
    }
}

/// A check that settles in and draws itself once the version is live.
#[component]
fn LiveMark() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = NodeRef::<Span>::new();
    let phase = RwSignal::new(Phase::Waiting);
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = mark.get() else {
            return;
        };
        let is_waiting = phase.get_untracked() == Phase::Waiting;
        if !is_waiting {
            return;
        }
        // Reading the element makes the page compute its waiting look, so
        // its next look moves from it.
        let _ = element.get_bounding_client_rect();
        phase.set(Phase::Moving);
        let moves_ms = DRAW_DELAY_MS + DRAW_MS;
        timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
    });
    let mark_style = move || mark_style_of(phase.get(), should_reduce_motion.get());
    let dash_array = move || dash_array_of(phase.get(), should_reduce_motion.get());
    let stroke_style = move || stroke_style_of(phase.get(), should_reduce_motion.get());

    view! {
        <span
            node_ref=mark
            aria-hidden="true"
            style=mark_style
            class="bg-success/10 text-success-foreground flex size-10 items-center justify-center rounded-full"
        >
            <svg viewBox="0 0 20 20" class="size-5">
                <path
                    d=CHECK_PATH
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.75"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    pathLength="1"
                    stroke-dashoffset="0"
                    stroke-dasharray=dash_array
                    style=stroke_style
                ></path>
            </svg>
        </span>
    }
}

/// What the sheet shows once the version is live.
#[component]
fn LiveNote(
    title_id: String,
    #[prop(into)] live_version: Signal<u32>,
    on_close: Callback<()>,
) -> impl IntoView {
    let title = move || format!("Version {} is live", live_version.get());

    view! {
        <div class="flex flex-col items-start gap-3">
            <LiveMark />
            <div class="flex flex-col gap-1">
                <h2 id=title_id class=LIVE_TITLE>
                    {title}
                </h2>
                <p class="text-muted-foreground text-[13px]">
                    "Every new conversation uses it. The version before it is kept for a rollback."
                </p>
            </div>
            <Button
                r#type="button"
                attr:data-review-first="true"
                on_click=move |_| on_close.run(())
                class="self-end"
            >
                "Done"
            </Button>
        </div>
    }
}

/// What changed, how the sample prompts did, and the button that
/// publishes.
#[component]
fn DraftReview(
    title_id: String,
    #[prop(into)] state: Signal<BuilderState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_publish: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let live_version = Memo::new(move |_| state.with(|state| state.live_version));
    let publish = Memo::new(move |_| state.with(|state| state.publish));
    let changes = Memo::new(move |_| state.with(changes_of));
    let has_no_changes = move || changes.with(Vec::is_empty);
    let is_pending = Signal::derive(move || publish.get() == PublishStatus::Pending);
    let has_failed = Signal::derive(move || publish.get() == PublishStatus::Failed);
    let cannot_publish = Signal::derive(move || !state.with(can_publish));
    let next_version = move || live_version.get() + 1;
    let title = move || format!("Publish version {}", next_version());
    let keeps_line = move || {
        let version = live_version.get();
        format!("Version {version} keeps answering until this one is live.")
    };
    let changed_line = move || format!("Changed since version {}", live_version.get());
    let failed_line = move || {
        let version = live_version.get();
        format!(
            " The service did not answer in time. Version {version} is still live and nothing changed."
        )
    };
    let morph_state = Signal::derive(move || publish_state_of(publish.get()));
    let labels = Signal::derive(move || publish_labels_of(publish.get(), next_version()));
    let publish_class = Signal::derive(move || {
        let is_publish_pressed = pressed.get() == Some("publish");
        pressed_solid_of(is_publish_pressed).to_string()
    });
    // Built inside the list, so each row's swaps find what they need.
    let sample_rows = move || {
        let indexed = SAMPLES.iter().enumerate();
        let rows = indexed.map(|(index, sample)| {
            let status = Memo::new(move |_| state.with(|state| state.samples[index]));
            view! { <SampleRow sample=*sample status=status /> }
        });
        rows.collect_view()
    };

    view! {
        <div class="flex flex-col gap-1.5 pe-8">
            <h2 id=title_id class=LIVE_TITLE>
                {title}
            </h2>
            <p class="text-muted-foreground text-[13px]">{keeps_line}</p>
        </div>

        <div class="flex flex-col gap-1.5">
            <h3 class="text-muted-foreground text-xs">{changed_line}</h3>
            <Show when=has_no_changes>
                <p class="text-[13px]">"Nothing changed, so there is nothing to publish"</p>
            </Show>
            <ul class="flex flex-col gap-1">
                <For each=move || changes.get() key=|change| change.clone() let:change>
                    <li class="flex gap-2 text-[13px]">
                        <span aria-hidden="true" class=CHANGE_DOT></span>
                        {change}
                    </li>
                </For>
            </ul>
        </div>

        <div class="flex flex-col gap-1">
            <h3 class="text-muted-foreground text-xs">"Sample prompts"</h3>
            <ul class="flex flex-col">{sample_rows}</ul>
        </div>

        <div aria-live="polite">
            <Fold open=has_failed>
                <p class=FAILED_NOTE>
                    <span class="text-destructive-ink font-medium">"Publishing failed."</span>
                    {failed_line}
                </p>
            </Fold>
        </div>

        <div class="flex flex-col-reverse gap-2 @sm:flex-row @sm:justify-end">
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                disabled=is_pending
                on_click=move |_| on_close.run(())
            >
                "Cancel"
            </Button>
            <MorphButton
                r#type="button"
                attr:data-review-first="true"
                state=morph_state
                labels=labels
                disabled=cannot_publish
                on_click=move |_| on_publish.run(())
                class=publish_class
            />
        </div>
    }
    .into_any()
}

/// Drawn inside the block, so the demonstration never opens a layer over
/// the rest of the page.
#[component]
pub fn ReviewPanel(
    #[prop(into)] state: Signal<BuilderState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_publish: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let title_id = StoredValue::new(use_id());
    let is_open = Signal::derive(move || state.with(|state| state.is_review_open));
    let publish = Memo::new(move |_| state.with(|state| state.publish));
    let live_version = Memo::new(move |_| state.with(|state| state.live_version));
    let is_live = move || publish.get() == PublishStatus::Done;
    let is_draft = move || !is_live();
    let is_pending = Signal::derive(move || publish.get() == PublishStatus::Pending);
    let draft_review = move || {
        view! {
            <DraftReview
                title_id=title_id.get_value()
                state=state
                pressed=pressed
                on_publish=on_publish
                on_close=on_close
            />
        }
    };

    view! {
        <InlineSheet
            labelled_by=title_id.get_value()
            close_label="Close the review"
            side=InlineSheetSide::Center
            closer=InlineSheetCloser::None
            is_open=is_open
            panel_class="text-card-foreground p-6"
            on_close=on_close
        >
            <AnimatedSize content_class="flex flex-col gap-4">
                <Show when=is_live fallback=draft_review>
                    <LiveNote
                        title_id=title_id.get_value()
                        live_version=live_version
                        on_close=on_close
                    />
                </Show>
            </AnimatedSize>
            <Show when=is_draft>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close"
                    disabled=is_pending
                    on_click=move |_| on_close.run(())
                    class="text-muted-foreground absolute top-3 right-3"
                >
                    <XIcon />
                </Button>
            </Show>
        </InlineSheet>
    }
}
