use gpui::Role;
use ndekoui_gpui::icons::{BlocksIcon, LoaderIcon, MinusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    CallStatus, PlanStep, RunSnapshot, RunStatus, StepStatus, ToolCall,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::live_duration::LiveDuration;

use super::data::call_brand_of;

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

fn step_title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn call_fallback_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn run_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not started",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn is_live(status: RunStatus) -> bool {
    let is_running = status == RunStatus::Running;
    let is_waiting = status == RunStatus::Waiting;
    is_running || is_waiting
}

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_text_of(status: StepStatus) -> Look {
    if status == StepStatus::Upcoming {
        return Look::new().text_color(theme().muted_foreground);
    }
    if status == StepStatus::Skipped {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through();
    }
    Look::new().text_color(theme().foreground)
}

fn key_of_call(call: &ToolCall) -> String {
    call.id.clone()
}

pub fn done_steps_of(run: &RunSnapshot) -> usize {
    let done = run
        .plan
        .iter()
        .filter(|step| step.status == StepStatus::Done);
    done.count()
}

struct StepGlyph {
    key: Key,
    status: StepStatus,
}

component!(StepGlyph);

impl StepGlyph {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StepGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == StepStatus::Done {
            return DrawnCheck::new()
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element();
        }
        if status == StepStatus::Running {
            return LoaderIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().primary_ink)
                        .size_4()
                        .animate(Animation::Spin),
                )
                .into_any_element();
        }
        if status == StepStatus::Skipped {
            return MinusIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().foreground.opacity(0.25))
                    .size(px(14.0))
                    .rounded_full(),
            )
            .into_any_element()
    }
}

struct CallTile {
    key: Key,
    brand: Option<BrandSlug>,
}

component!(CallTile);

impl CallTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            brand: None,
        }
    }

    pub fn brand(mut self, brand: BrandSlug) -> Self {
        self.brand = Some(brand);
        self
    }
}

impl RenderOnce for CallTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { brand, .. } = self;

        let Some(brand) = brand else {
            return div()
                .look(call_fallback_tile_look())
                .child(BlocksIcon::new().look(Look::new().size_3p5()))
                .into_any_element();
        };
        BrandTile::new()
            .brand(brand)
            .size(BrandTileSize::Lg)
            .into_any_element()
    }
}

struct PlanRow {
    key: Key,
    step: PlanStep,
}

component!(PlanRow);

impl PlanRow {
    #[track_caller]
    pub fn new(step: PlanStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for PlanRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let status = step.status;
        let step_word = step_word_of(status);
        let title_look = cn([step_title_look(), step_text_of(status)]);

        div()
            .look(
                Look::new()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .size(px(18.0))
                            .flex_shrink_0()
                            .items_center()
                            .justify_center(),
                    )
                    .child(
                        Swap::new()
                            .swap_key(status.name())
                            .content(move || StepGlyph::new(status)),
                    )
                    .child(div().look(Look::new().sr_only()).child(step_word)),
            )
            .child(div().look(title_look).child(step.title))
    }
}

struct CallItem {
    key: Key,
    call: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CallItem);

impl CallItem {
    #[track_caller]
    pub fn new(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            call,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CallItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let brand = call_brand_of(&call.tool);
        let is_running = call.status == CallStatus::Running;

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_10()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(CallTile::new().when_some(brand, |parent, brand| parent.brand(brand)))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(call.label.clone()),
                    )
                    .child(
                        LiveDuration::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_10()
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .item(call.timespan())
                            .is_running(is_running),
                    )
                    .child(CallStatusMark::new().status(call.status)),
            )
            .carried(presence)
    }
}

struct CallList {
    key: Key,
    calls: Vec<ToolCall>,
    motion: PresenceMotion,
}

component!(CallList);

impl CallList {
    #[track_caller]
    pub fn new(calls: Vec<ToolCall>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            calls,
            motion,
        }
    }
}

impl RenderOnce for CallList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { calls, motion, .. } = self;

        let list = use_presence_list(window, cx, &calls, key_of_call, PresenceMode::Sync);
        let rows = list.rows();

        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Region)
            .aria_label("Tool calls")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Tool calls"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        rows.into_iter()
                            .map(|row| CallItem::new(row.item, row.presence, motion).key(row.key)),
                    ),
            )
    }
}

pub struct RunPanel {
    key: Key,
    run: RunSnapshot,
    look: Look,
}

component!(RunPanel);

#[allow(dead_code)]
impl RunPanel {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RunPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, look, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let has_started = run.status != RunStatus::Idle;
        let has_calls = !run.calls.is_empty();
        let run_word = run_word_of(run.status);
        let is_running = is_live(run.status);
        let looks = cn([Look::new().flex().flex_col().gap_5(), look]);

        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Cost so far"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(run.usage.cost_usd)
                                    .format(COST_FORMAT),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Swap::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .swap_key(run_word)
                                    .content(move || run_word),
                            )
                            .child(
                                LiveDuration::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_12()
                                            .text_right(),
                                    )
                                    .item(run.timespan())
                                    .is_running(is_running),
                            ),
                    ),
            )
            .when(!has_started, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .bg(theme().foreground.opacity(0.04))
                                .rounded(theme().radius_lg)
                                .p_3()
                                .text_size(px(13.0)),
                        )
                        .child("The plan, each tool call and the cost show up here once you send."),
                )
            })
            .when(has_started, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .role(Role::Region)
                        .aria_label("Plan")
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Plan"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .children(
                                    run.plan
                                        .clone()
                                        .into_iter()
                                        .map(|step| PlanRow::new(step.clone()).key(step.id)),
                                ),
                        ),
                )
            })
            .when(has_calls, |parent| {
                parent.child(CallList::new(run.calls.clone(), row_motion))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_auto()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative costs and durations"),
            )
    }
}
