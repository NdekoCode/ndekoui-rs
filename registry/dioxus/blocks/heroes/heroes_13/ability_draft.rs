use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::RotateCcwIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;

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
/// stream in. A new round streams again from the first word: its text is
/// keyed by the round, so it mounts again.
#[component]
fn DraftBody(stage: DraftStage, round: u32, is_active: bool) -> Element {
    if stage == DraftStage::Reading {
        let words = words_of(DRAFT_REPLY);
        return rsx! {
            p { class: BODY,
                StreamedWords { words, shown: 0, is_streaming: true }
            }
        };
    }
    let is_streaming = stage == DraftStage::Drafting;
    let rounds = [round];

    rsx! {
        p { class: BODY,
            for current_round in rounds {
                StreamedText {
                    key: "{current_round}",
                    text: DRAFT_REPLY,
                    is_streaming,
                    is_active,
                    word_ms: WORD_MS,
                }
            }
        }
    }
}

/// A message comes in, the reply drafts itself, and nothing is sent until
/// someone presses Send.
#[component]
pub fn DraftDemo() -> Element {
    let mut stage = use_signal(|| DraftStage::Reading);
    let mut round = use_signal(|| 0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<&'static str>();
    let steps = vec![
        AutoplayStep::new(send_after_ms(), move || press.call("send")),
        AutoplayStep::new(PRESS_TO_SENT_MS, move || stage.set(DraftStage::Sent)),
        AutoplayStep::new(HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || stage.set(DraftStage::Reading));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    use_resting_state(should_reduce_motion, DraftStage::Ready, stage);
    use_cleanup_effect(move || {
        let current = stage();
        let _ = round();
        let in_view = autoplay.is_in_view();
        let Some(wait) = wait_of(current) else {
            return;
        };
        if !in_view {
            return;
        }
        let next = next_stage_of(current);
        let mut target = stage;
        let timer = start_timeout(move || target.set(next), wait);
        on_cleanup(move || timer.clear());
    });
    let current = stage();
    let can_send = current == DraftStage::Ready;
    let can_redraft = can_redraft_in(current);
    let status_word = status_word_of(current);
    let send_label = send_label_of(current);
    let has_sent = current == DraftStage::Sent;
    let is_send_pressed = pressed() == Some("send");
    let send_class = pressed_solid_of(is_send_pressed);
    let redraft = move |_: MouseEvent| {
        round.with_mut(|current| *current += 1);
        stage.set(DraftStage::Drafting);
    };

    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: CARD,
            div { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-3",
                div { class: "flex items-center gap-2.5",
                    Avatar {
                        class: "size-6",
                        seed: INCOMING.from,
                        role: "img",
                        aria_label: INCOMING.from,
                    }
                    p { class: "text-[13px] font-medium", "{INCOMING.from}" }
                    p { class: "text-muted-foreground ms-auto text-xs tabular-nums",
                        "{INCOMING.time}"
                    }
                }
                p { class: "text-[13px] leading-relaxed text-pretty", "{INCOMING.text}" }
            }
            div { class: "flex flex-col gap-2 px-1",
                div { class: "flex items-center gap-2",
                    MeshTile { seed: ASSISTANT_NAME, size: MeshTileSize::Md }
                    p { class: "text-muted-foreground text-xs font-medium", "Draft reply" }
                    p {
                        aria_live: "polite",
                        class: "text-muted-foreground ms-auto flex items-center gap-1.5 text-xs",
                        if has_sent {
                            DrawnCheck {
                                tone: DrawnCheckTone::Success,
                                entrance: DrawnCheckEntrance::Pop,
                            }
                        }
                        Swap { swap_key: status_word, "{status_word}" }
                    }
                }
                DraftBody {
                    stage: current,
                    round: round(),
                    is_active: autoplay.is_in_view(),
                }
            }
            div { class: "flex items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !can_redraft,
                    focusable_when_disabled: true,
                    onclick: redraft,
                    RotateCcwIcon {}
                    "Redraft"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    disabled: !can_send,
                    focusable_when_disabled: true,
                    onclick: move |_| stage.set(DraftStage::Sent),
                    class: send_class,
                    Swap { swap_key: send_label, "{send_label}" }
                }
            }
        }
    }
}
