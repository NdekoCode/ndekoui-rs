use gpui::Role;
use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{
    CallStatus, PlanStep, RunStatus, SeriesSlot, StepStatus, ToolCall, series_color_of,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use super::data::{AGENT, TOOLS, Tool};
use super::run_script::session;

const DONE_MESSAGE: &str =
    "Run finished: the release notes are drafted and a pull request is open.";

fn step_title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .transition(Moves::COLORS, 200, Curve::Default)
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

fn run_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn tool_of(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

fn result_of(call: &ToolCall) -> String {
    if let Some(JsonValue::String(output)) = &call.output {
        return output.clone();
    }
    String::new()
}

fn announcement_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Done {
        return DONE_MESSAGE;
    }
    ""
}

fn title_look_of(status: StepStatus) -> Look {
    if status == StepStatus::Upcoming {
        return cn([
            step_title_look(),
            Look::new().text_color(theme().muted_foreground),
        ]);
    }
    step_title_look()
}

fn key_of_call(call: &ToolCall) -> String {
    call.id.clone()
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
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element();
        }
        if status == StepStatus::Running {
            return LoaderIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .animate(Animation::Spin),
                )
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().foreground.opacity(0.25))
                    .size_3p5()
                    .rounded_full(),
            )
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
        let title_look = title_look_of(status);
        let step_word = step_word_of(status);

        div()
            .look(
                Look::new()
                    .flex()
                    .h_7()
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
                    ),
            )
            .child(
                div()
                    .look(title_look)
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("{step_word}: ")),
                    )
                    .child(step.title.clone()),
            )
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
        let tool = tool_of(&call.tool);
        let is_running = call.status == CallStatus::Running;
        let is_done = call.status == CallStatus::Done;
        let result = result_of(&call);
        let tile = tool.map(|tool| {
            BrandTile::new()
                .brand(tool.brand)
                .size(BrandTileSize::Lg)
                .title(tool.name)
                .into_any_element()
        });

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5().pb_2())
                    .children(tile)
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .py_1()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(call.label.clone()),
                            )
                            .child(
                                Fold::new().open(is_done).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(result),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                LiveDuration::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_11()
                                            .text_right()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .item(call.timespan())
                                    .is_running(is_running),
                            )
                            .child(CallStatusMark::new().status(call.status)),
                    ),
            )
            .carried(presence)
    }
}

pub struct LiveRun {
    key: Key,
}

component!(LiveRun);
ndekoui_gpui::default_new!(LiveRun);

#[allow(dead_code)]
impl LiveRun {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LiveRun {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let run = session.state();
        let is_autoplaying = session.is_autoplaying();
        let list = use_presence_list(window, cx, &run.calls, key_of_call, PresenceMode::Sync);
        let rows = list.rows();
        let presence = row_presence_of(should_reduce_motion());
        let is_running = run.status == RunStatus::Running;
        let run_word = run_word_of(run.status);
        let can_replay = session.is_finished() && !is_autoplaying;
        let announcement = announcement_of(run.status);
        let message = spoken_unless(is_autoplaying, announcement);
        let group_label = format!("Run of {}: {}", AGENT.name, run.title);

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(cn([
                    Look::new().min_h(kept.min_height()),
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .flex()
                        .min_h(rems(21.0))
                        .w_full()
                        .flex_col()
                        .rounded(theme().radius_2xl)
                        .p_1p5()
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                            .blur_radius(px(2.0))])
                        .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                ]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .relative()
                                .flex()
                                .flex_1()
                                .flex_col()
                                .gap_3()
                                .rounded(theme().radius_2xl + px(-6.0))
                                .p_4(),
                        )
                        .role(Role::Group)
                        .aria_label(group_label)
                        .child(Wash::new().color(theme().info).is_shown(is_running))
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2p5())
                                .child(
                                    MeshTile::new()
                                        .seed(AGENT.name)
                                        .color(series_color_of(SeriesSlot::One))
                                        .size(MeshTileSize::Lg),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(AGENT.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(run.title.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_shrink_0()
                                                .flex_col()
                                                .items_end()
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
                        .child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .aria_label("Plan")
                                .children(
                                    run.plan.clone().into_iter().map(|step| {
                                        PlanRow::new(step.clone()).key(step.id.clone())
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .aria_label("Tool calls")
                                .children(rows.into_iter().map(|row| {
                                    CallItem::new(row.item, row.presence, presence)
                                        .key(row.key.clone())
                                })),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_h_9()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .pl_2p5()
                                .pr_1(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Illustrative run"),
                        )
                        .child(
                            ReplayButton::new()
                                .is_shown(can_replay)
                                .on_replay({ move |_| session.restart() }),
                        ),
                )
                .child(LiveRegion::new().message(message.to_string()))
                .child(session.probe())
                .child(kept.probe()),
        )
    }
}
