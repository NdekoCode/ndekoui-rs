use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::prelude::*;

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

use super::abilities::{demo_card_look, small_label_look};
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

fn draft_body(stage: DraftStage, round: u32, is_active: bool) -> impl IntoElement {
    let body = Look::new().text_sm().line_height(relative(1.625));
    let is_reading = stage == DraftStage::Reading;
    if is_reading {
        let words = StreamedWords::new()
            .words(words_of(DRAFT_REPLY))
            .shown(0)
            .is_streaming(true);
        return div().look(body).child(words);
    }
    let text = StreamedText::new()
        .key(format!("round-{round}"))
        .text(DRAFT_REPLY)
        .is_streaming(stage == DraftStage::Drafting)
        .is_active(is_active)
        .word_ms(WORD_MS);
    div().look(body).child(text)
}

fn incoming_message() -> impl IntoElement {
    let card = Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3();
    let name = Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM);
    let time = Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .text_xs()
        .line_height(rems(1.0))
        .tabular();
    let text = Look::new().text_size(px(13.0)).line_height(relative(1.625));
    div()
        .look(card)
        .child(
            div()
                .look(Look::new().flex().items_center().gap_2p5())
                .child(
                    Avatar::new()
                        .look(Look::new().size_6())
                        .seed(INCOMING.from)
                        .role(Role::Image)
                        .aria_label(INCOMING.from),
                )
                .child(div().look(name).child(INCOMING.from))
                .child(div().look(time).child(INCOMING.time)),
        )
        .child(div().look(text).child(INCOMING.text))
}

fn draft_head(stage: DraftStage) -> impl IntoElement {
    let status_word = status_word_of(stage);
    let has_sent = stage == DraftStage::Sent;
    let status = Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0));
    div()
        .look(Look::new().flex().items_center().gap_2())
        .child(MeshTile::new().seed(ASSISTANT_NAME).size(MeshTileSize::Md))
        .child(div().look(small_label_look()).child("Draft reply"))
        .child(
            div()
                .look(status)
                .when(has_sent, |parent| {
                    parent.child(
                        DrawnCheck::new()
                            .tone(DrawnCheckTone::Success)
                            .entrance(DrawnCheckEntrance::Pop),
                    )
                })
                .child(
                    Swap::new()
                        .swap_key(status_word)
                        .content(move || status_word),
                ),
        )
}

pub struct DraftDemo {
    key: Key,
}

component!(DraftDemo);
ndekoui_gpui::default_new!(DraftDemo);

impl DraftDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DraftDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_signal(window, cx, || DraftStage::Reading);
        let round = use_signal(window, cx, || 0_u32);
        let is_still = prefers_reduced_motion(cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let steps = vec![
            AutoplayStep::new(send_after_ms(), move || press.call("send")),
            AutoplayStep::new(PRESS_TO_SENT_MS, move || stage.set(DraftStage::Sent)),
            AutoplayStep::new(HOLD_MS, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || stage.set(DraftStage::Reading));
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        use_resting_state(window, cx, is_still, DraftStage::Ready, stage);
        use_cleanup_effect(window, cx, move || {
            let current = stage.get();
            let _ = round.get();
            let is_in_view = autoplay.is_in_view();
            let Some(wait) = wait_of(current) else {
                return;
            };
            if !is_in_view {
                return;
            }
            let next = next_stage_of(current);
            let timer = start_timeout(move || stage.set(next), wait);
            on_cleanup(move || timer.clear());
        });
        let current = stage.get();
        let can_send = current == DraftStage::Ready;
        let can_redraft = can_redraft_in(current);
        let send_label = send_label_of(current);
        let is_send_pressed = pressed.get() == Some("send");
        let redraft = move || {
            round.with_mut(|current| *current += 1);
            stage.set(DraftStage::Drafting);
        };
        let actions = div()
            .look(Look::new().flex().items_center().justify_end().gap_2())
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(!can_redraft)
                    .focusable_when_disabled(true)
                    .on_click(move |_| redraft())
                    .child(RotateCcwIcon::new())
                    .child("Redraft"),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .disabled(!can_send)
                    .focusable_when_disabled(true)
                    .on_click(move |_| stage.set(DraftStage::Sent))
                    .look(pressed_solid_of(is_send_pressed))
                    .child(Swap::new().swap_key(send_label).content(move || send_label)),
            );
        div()
            .look(demo_card_look().min_h(kept.min_height()))
            .child(incoming_message())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().px_1())
                    .child(draft_head(current))
                    .child(draft_body(current, round.get(), autoplay.is_in_view())),
            )
            .child(actions)
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
