use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::RotateCcwIcon;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{hold, pressed_solid_of, use_press};
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::{StreamedText, StreamedWords};

use super::data::{ASSISTANT_NAME, DRAFT_REPLY, INCOMING};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DraftStage {
    Reading,
    Drafting,
    Ready,
    Sent,
}

const WORD_MS: u32 = 45;

const READING_MS: u64 = 1300;

const DRAFT_SETTLE_MS: u64 = 500;

const SEND_LEAD_MS: u64 = 1200;

const PRESS_TO_SENT_MS: f64 = 240.0;

const HOLD_MS: f64 = 3200.0;

const LOOP_AFTER_MS: f64 = 1000.0;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]";

const BODY: &str = "text-sm leading-relaxed text-pretty";

fn draft_ms() -> u64 {
    let word_count = words_of(DRAFT_REPLY).len() as u64;
    let words_ms = word_count * u64::from(WORD_MS);
    words_ms + DRAFT_SETTLE_MS
}

fn send_after_ms() -> f64 {
    let total = READING_MS + draft_ms() + SEND_LEAD_MS;
    total as f64
}

fn status_word_of(stage: DraftStage) -> &'static str {
    match stage {
        DraftStage::Reading => "Reading the message",
        DraftStage::Drafting => "Drafting",
        DraftStage::Ready => "Waiting for your yes",
        DraftStage::Sent => "Sent",
    }
}

fn send_label_of(stage: DraftStage) -> &'static str {
    if stage == DraftStage::Sent {
        return "Sent";
    }
    "Send reply"
}

fn wait_of(stage: DraftStage) -> Option<u64> {
    if stage == DraftStage::Reading {
        return Some(READING_MS);
    }
    if stage == DraftStage::Drafting {
        return Some(draft_ms());
    }
    None
}

fn next_stage_of(stage: DraftStage) -> DraftStage {
    if stage == DraftStage::Reading {
        return DraftStage::Drafting;
    }
    DraftStage::Ready
}

fn can_redraft_in(stage: DraftStage) -> bool {
    let is_ready = stage == DraftStage::Ready;
    let is_sent = stage == DraftStage::Sent;
    is_ready || is_sent
}

/// The reply: its words wait in place while the message is read, then
/// stream in. A new round streams again from the first word.
#[component]
fn DraftBody(
    stage: Signal<DraftStage>,
    round: Signal<u32>,
    is_active: Signal<bool>,
) -> impl IntoView {
    let body_key = Memo::new(move |_| {
        let is_reading = stage.get() == DraftStage::Reading;
        (is_reading, round.get())
    });
    let is_streaming = Signal::derive(move || stage.get() == DraftStage::Drafting);
    let body = move || {
        let (is_reading, _) = body_key.get();
        if is_reading {
            let words = words_of(DRAFT_REPLY);
            return view! {
                <p class=BODY>
                    <StreamedWords words=words shown=0_usize is_streaming=true />
                </p>
            }
            .into_any();
        }
        view! {
            <p class=BODY>
                <StreamedText
                    text=DRAFT_REPLY.to_string()
                    is_streaming=is_streaming
                    is_active=is_active
                    word_ms=WORD_MS
                />
            </p>
        }
        .into_any()
    };

    view! { {body} }
}

/// A message comes in, the reply drafts itself, and nothing is sent until
/// someone presses Send.
#[component]
pub fn DraftDemo() -> impl IntoView {
    let stage = RwSignal::new(DraftStage::Reading);
    let round = RwSignal::new(0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<&'static str>();
    let steps = vec![
        AutoplayStep::new(send_after_ms(), move || press.run("send")),
        AutoplayStep::new(PRESS_TO_SENT_MS, move || stage.set(DraftStage::Sent)),
        AutoplayStep::new(HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || stage.set(DraftStage::Reading));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_in_view = autoplay.is_in_view;
    let cannot_send = Signal::derive(move || stage.get() != DraftStage::Ready);
    let cannot_redraft = Signal::derive(move || !can_redraft_in(stage.get()));
    let status_word = Signal::derive(move || status_word_of(stage.get()).to_string());
    let send_label = Signal::derive(move || send_label_of(stage.get()).to_string());
    let has_sent = move || stage.get() == DraftStage::Sent;
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    use_kept_height(autoplay.node_ref);
    use_resting_state(should_reduce_motion, DraftStage::Ready, stage);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = stage.get();
        round.track();
        let in_view = is_in_view.get();
        let Some(wait) = wait_of(current) else {
            return;
        };
        if !in_view {
            return;
        }
        let next = next_stage_of(current);
        let timer = start_timeout(move || stage.set(next), wait);
        on_cleanup(move || timer.clear());
    });
    let redraft = move |_: ev::MouseEvent| {
        round.update(|current| *current += 1);
        stage.set(DraftStage::Drafting);
    };

    view! {
        <div node_ref=autoplay.node_ref class=CARD>
            <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-3">
                <div class="flex items-center gap-2.5">
                    <Avatar
                        class="size-6"
                        seed=INCOMING.from
                        attr:role="img"
                        attr:aria-label=INCOMING.from
                    />
                    <p class="text-[13px] font-medium">{INCOMING.from}</p>
                    <p class="text-muted-foreground ms-auto text-xs tabular-nums">{INCOMING.time}</p>
                </div>
                <p class="text-[13px] leading-relaxed text-pretty">{INCOMING.text}</p>
            </div>
            <div class="flex flex-col gap-2 px-1">
                <div class="flex items-center gap-2">
                    <MeshTile seed=ASSISTANT_NAME size=MeshTileSize::Md />
                    <p class="text-muted-foreground text-xs font-medium">"Draft reply"</p>
                    <p
                        aria-live="polite"
                        class="text-muted-foreground ms-auto flex items-center gap-1.5 text-xs"
                    >
                        <Show when=has_sent>
                            <DrawnCheck
                                tone=DrawnCheckTone::Success
                                entrance=DrawnCheckEntrance::Pop
                            />
                        </Show>
                        <Swap swap_key=status_word>{move || status_word.get()}</Swap>
                    </p>
                </div>
                <DraftBody stage=stage.into() round=round.into() is_active=is_in_view />
            </div>
            <div class="flex items-center justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=cannot_redraft
                    focusable_when_disabled=true
                    on_click=redraft
                >
                    <RotateCcwIcon />
                    "Redraft"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    disabled=cannot_send
                    focusable_when_disabled=true
                    on_click=move |_| stage.set(DraftStage::Sent)
                    class=send_class
                >
                    <Swap swap_key=send_label>{move || send_label.get()}</Swap>
                </Button>
            </div>
        </div>
    }
}
