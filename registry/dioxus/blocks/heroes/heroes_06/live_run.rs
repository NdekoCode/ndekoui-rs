use dioxus::prelude::*;
use ndekoui_dioxus::icons::LoaderIcon;
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

const AGENT_COLOR: &str = series_color_of(SeriesSlot::One);

const DONE_MESSAGE: &str =
    "Run finished: the release notes are drafted and a pull request is open.";

const STEP_TITLE: &str = "min-w-0 flex-1 truncate transition-colors duration-200";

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

fn title_class_of(status: StepStatus) -> String {
    if status == StepStatus::Upcoming {
        return cn(&[STEP_TITLE, "text-muted-foreground"]);
    }
    STEP_TITLE.to_string()
}

fn key_of_call(call: &ToolCall) -> String {
    call.id.clone()
}

/// What a step shows beside its title: a drawn check once done, a spinner
/// while it runs, a ring before.
#[component]
fn StepGlyph(status: StepStatus) -> Element {
    if status == StepStatus::Done {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        };
    }
    if status == StepStatus::Running {
        return rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        };
    }
    rsx! {
        span { class: "hairline-ring ring-foreground/25 size-3.5 rounded-full" }
    }
}

/// One step of the plan; its glyph swaps as its status moves on.
#[component]
fn PlanRow(step: PlanStep) -> Element {
    let status = step.status;
    let title_class = title_class_of(status);
    let step_word = step_word_of(status);

    rsx! {
        li { class: "flex h-7 items-center gap-2.5 text-[13px]",
            span { class: "flex size-[18px] shrink-0 items-center justify-center",
                Swap { swap_key: status.name(),
                    StepGlyph { status }
                }
            }
            span { class: title_class,
                span { class: "sr-only", "{step_word}: " }
                "{step.title}"
            }
        }
    }
}

/// A tool call, entering, at rest or leaving. What it found unfolds under
/// it once it is done; its time sits in a box of its own width.
#[component]
fn CallItem(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let tool = tool_of(&call.tool);
    let is_running = call.status == CallStatus::Running;
    let is_done = call.status == CallStatus::Done;
    let result = result_of(&call);
    let tile = tool.map(|tool| {
        rsx! {
            BrandTile {
                brand: tool.brand,
                size: BrandTileSize::Lg,
                title: tool.name,
            }
        }
    });

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-start gap-2.5 pb-2",
                {tile}
                div { class: "flex min-w-0 flex-1 flex-col",
                    p { class: "py-1 text-[13px] leading-5 text-pretty", "{call.label}" }
                    Fold { open: is_done,
                        p { class: "text-muted-foreground text-xs text-pretty", "{result}" }
                    }
                }
                span { class: "flex h-7 shrink-0 items-center gap-2",
                    LiveDuration {
                        item: call.timespan(),
                        is_running,
                        class: "text-muted-foreground w-11 text-end text-xs",
                    }
                    CallStatusMark { status: call.status }
                }
            }
        }
    }
}

/// A small run of the agent, playing beside the hero: the plan ticks while
/// two tools are called and their results unfold, under the ink of a run in
/// progress. Clicking in it lets the run end; Replay starts it again.
#[component]
pub fn LiveRun() -> Element {
    let session = use_session(session());
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
    let run = session.state();
    let is_autoplaying = session.is_autoplaying();
    let list = use_presence_list(&run.calls, key_of_call, PresenceMode::Sync);
    let rows = list.rows();
    let presence = row_presence_of(should_reduce_motion());
    let is_running = run.status == RunStatus::Running;
    let run_word = run_word_of(run.status);
    let can_replay = session.is_finished() && !is_autoplaying;
    let announcement = announcement_of(run.status);
    let message = spoken_unless(is_autoplaying, announcement);
    let group_label = format!("Run of {}: {}", AGENT.name, run.title);

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-[21rem] w-full flex-col rounded-2xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div {
                    role: "group",
                    aria_label: group_label,
                    class: "bg-foreground/[0.03] relative isolate flex flex-1 flex-col gap-3 rounded-[calc(var(--radius-2xl)-0.375rem)] p-4",
                    Wash { color: "var(--info)", is_shown: is_running }
                    div { class: "flex items-center gap-2.5",
                        MeshTile {
                            seed: AGENT.name,
                            color: AGENT_COLOR,
                            size: MeshTileSize::Lg,
                        }
                        div { class: "flex min-w-0 flex-1 flex-col",
                            p { class: "truncate text-[13px] font-medium", "{AGENT.name}" }
                            p { class: "text-muted-foreground truncate text-xs", "{run.title}" }
                        }
                        div { class: "flex shrink-0 flex-col items-end text-xs",
                            Swap { swap_key: run_word, class: "font-medium", "{run_word}" }
                            LiveDuration {
                                item: run.timespan(),
                                is_running,
                                class: "text-muted-foreground w-12 text-end",
                            }
                        }
                    }
                    ol { aria_label: "Plan", class: "flex flex-col",
                        for step in run.plan.clone() {
                            PlanRow { key: "{step.id}", step }
                        }
                    }
                    ul { aria_label: "Tool calls", class: "flex flex-col",
                        for row in rows {
                            CallItem {
                                key: "{row.key}",
                                call: row.item,
                                presence: row.presence,
                                motion: presence,
                            }
                        }
                    }
                }
                div { class: "flex min-h-9 items-center justify-between gap-2 ps-2.5 pe-1",
                    span { class: "text-muted-foreground text-xs", "Illustrative run" }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
