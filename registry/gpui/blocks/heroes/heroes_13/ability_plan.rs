use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::abilities::{demo_card_look, small_label_look};
use super::data::{
    DAY_EVENTS, DAY_HOURS, DAY_START_HOUR, DayEvent, MOVED_REVIEW_START, NEW_EVENT, PLAN_NOTES,
};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanStage {
    Calm,
    Clash,
    Moved,
}

const CLASH_AFTER_MS: f64 = 1500.0;

const MOVED_AFTER_MS: f64 = 1900.0;

const HOLD_MS: f64 = 3600.0;

const LOOP_AFTER_MS: f64 = 1200.0;

const HOUR_REMS: f64 = 3.0;

const BLOCK_INSET_REMS: f64 = 0.125;

/// A block of the day, moved to its hour.
fn block_look(start: f64, hours: f64) -> Look {
    let top = start * HOUR_REMS + BLOCK_INSET_REMS;
    let height = hours * HOUR_REMS - BLOCK_INSET_REMS * 2.0;
    Look::new()
        .absolute()
        .top_0()
        .right_0()
        .flex()
        .flex_col()
        .justify_center()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .translate_y(rems(top as f32))
        .h(rems(height as f32))
        .transition(
            Moves::MOVE | Moves::OPACITY | Moves::COLORS,
            500,
            Curve::OutStrong,
        )
}

fn start_of(event: &DayEvent, stage: PlanStage) -> f64 {
    let is_review = event.id == "review";
    let has_moved = stage == PlanStage::Moved;
    if is_review && has_moved {
        return MOVED_REVIEW_START;
    }
    event.start
}

fn tone_of_stage(stage: PlanStage) -> StatusOrbTone {
    if stage == PlanStage::Clash {
        return StatusOrbTone::Warning;
    }
    StatusOrbTone::Success
}

fn note_of_stage(stage: PlanStage) -> &'static str {
    if stage == PlanStage::Clash {
        return PLAN_NOTES.overlap;
    }
    if stage == PlanStage::Moved {
        return PLAN_NOTES.moved;
    }
    PLAN_NOTES.calm
}

fn is_clashing(event: &DayEvent, stage: PlanStage) -> bool {
    let is_review = event.id == "review";
    is_review && stage == PlanStage::Clash
}

fn event_block(event: &DayEvent, stage: PlanStage) -> impl IntoElement + use<> {
    let mut paper = theme().foreground.opacity(0.06);
    let mut ink = theme().foreground;
    if is_clashing(event, stage) {
        paper = theme().warning.opacity(0.1);
        ink = theme().warning_foreground;
    }
    let block = block_look(start_of(event, stage), event.hours);
    let time = Look::new().text_color(theme().muted_foreground).tabular();
    div()
        .id(event.id)
        .look(block.left_0().bg(paper).text_color(ink))
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .child(event.title),
        )
        .child(div().look(time).child(event.time_label))
}

fn new_event_block(is_still: bool) -> impl IntoElement {
    let block = block_look(NEW_EVENT.start, NEW_EVENT.hours)
        .left_6()
        .z(10)
        .bg(theme().info.opacity(0.1))
        .text_color(theme().info_foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .starting(|look| {
            let look = look.opacity(0.0);
            if is_still {
                return look;
            }
            look.translate_x(rems(1.5))
        });
    div()
        .id(NEW_EVENT.id)
        .look(block)
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .child(NEW_EVENT.title),
        )
        .child(
            div()
                .look(Look::new().tabular())
                .child(NEW_EVENT.time_label),
        )
}

fn day(stage: PlanStage, is_still: bool) -> impl IntoElement {
    let has_new_event = stage != PlanStage::Calm;
    let hours = Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_9()
        .flex_shrink_0()
        .flex_col()
        .text_xs()
        .line_height(rems(1.0))
        .tabular();
    let hour_labels = (0..DAY_HOURS).map(|index| {
        let label = format!("{}:00", DAY_START_HOUR + index);
        div().look(Look::new().h_12()).child(label)
    });
    let day_rems = DAY_HOURS as f32 * HOUR_REMS as f32;
    let events = DAY_EVENTS.iter();
    div()
        .look(Look::new().flex().gap_3())
        .child(div().look(hours).children(hour_labels))
        .child(
            div()
                .look(Look::new().relative().h(rems(day_rems)).min_w_0().flex_1())
                .children(events.map(|event| event_block(event, stage)))
                .when(has_new_event, |parent| {
                    parent.child(new_event_block(is_still))
                }),
        )
}

pub struct PlanDemo {
    key: Key,
}

component!(PlanDemo);
ndekoui_gpui::default_new!(PlanDemo);

impl PlanDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PlanDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_signal(window, cx, || PlanStage::Calm);
        let steps = vec![
            AutoplayStep::new(CLASH_AFTER_MS, move || stage.set(PlanStage::Clash)),
            AutoplayStep::new(MOVED_AFTER_MS, move || stage.set(PlanStage::Moved)),
            AutoplayStep::new(HOLD_MS, hold),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || stage.set(PlanStage::Calm));
        let autoplay = use_autoplay(window, cx, steps, options);
        let is_handed_over = !autoplay.is_autoplaying();
        use_resting_state(window, cx, is_handed_over, PlanStage::Moved, stage);
        let kept = use_kept_height(window, cx);
        let current = stage.get();
        let note = note_of_stage(current);
        let has_clash = current == PlanStage::Clash;
        let is_still = prefers_reduced_motion(cx);
        let note_look = Look::new()
            .bg(theme().foreground.opacity(0.04))
            .flex()
            .min_h_10()
            .items_center()
            .gap_2p5()
            .rounded(theme().radius_lg)
            .px_2p5()
            .py_2()
            .text_size(px(13.0));
        div()
            .look(demo_card_look().min_h(kept.min_height()))
            .role(Role::Image)
            .aria_label("A sample day where a new event lands on top of another one and Murmura moves the one that can move")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1()
                            .pt_1(),
                    )
                    .child(div().look(small_label_look()).child("Thursday"))
                    .when(has_clash, |parent| {
                        parent.child(Chip::new().color(theme().warning).child("Overlap"))
                    }),
            )
            .child(day(current, is_still))
            .child(
                div()
                    .look(note_look)
                    .child(
                        StatusOrb::new()
                            .tone(tone_of_stage(current))
                            .size(StatusOrbSize::Sm),
                    )
                    .child(
                        Swap::new()
                            .swap_key(note)
                            .look(Look::new().min_w_0())
                            .content(move || note),
                    ),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
