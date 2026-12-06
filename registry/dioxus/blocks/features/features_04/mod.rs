pub mod approval_tile;
pub mod context_tile;
pub mod cost_tile;
pub mod data;
pub mod plan_tile;
pub mod prompt_tile;
pub mod session;
pub mod tile;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::ListChecksIcon;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::approval_tile::ApprovalTile;
use self::context_tile::ContextTile;
use self::cost_tile::CostTile;
use self::data::{APPROVAL, SECTION};
use self::plan_tile::PlanTile;
use self::prompt_tile::PromptTile;
use self::session::{
    Approval, LOOP_AFTER_MS, RunAction, RunState, TRAY_READ_MS, TrayStatus, done_count_of, initial,
    reducer, resting, script,
};

fn spoken_line_of(state: &RunState) -> String {
    if state.approval == Approval::Waiting {
        return format!("Ledgerfinch asks: {}. Approve or decline.", APPROVAL.title);
    }
    if state.approval == Approval::Approved {
        return "Approved, the matches are posted".to_string();
    }
    if state.approval == Approval::Declined {
        return "Declined, the step was skipped".to_string();
    }
    "".to_string()
}

/// Five tiles of one agent run, each the working control: a prompt with a
/// status tray, a plan that ticks, an approval that waits for you, a context
/// ring that fills and a cost that rolls.
#[component]
pub fn Features04() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        f64::from(LOOP_AFTER_MS),
    ));
    let is_autoplaying = use_memo(move || session.is_autoplaying());
    let state = use_memo(move || session.state());
    let pressed = use_memo(move || session.pressed());
    let is_finished = use_memo(move || session.is_finished());
    let restart = move || session.restart();
    let done_count = done_count_of(&state());
    let message = spoken_unless(is_autoplaying(), &spoken_line_of(&state())).to_string();
    let can_replay = is_finished() && !is_autoplaying();
    let kept = use_kept_height();
    let prompt = state.read().prompt.clone();
    let tray = state.read().tray;
    let is_send_pressed = pressed() == Some("send");
    let steps = state.read().steps.clone();
    let done_count_2 = done_count as i32;
    let approval = state.read().approval;
    let is_approve_pressed = pressed() == Some("approve");
    let percent = state.read().context;
    let cost = state.read().cost;
    use_cleanup_effect(move || {
        let is_reading = state.read().tray == TrayStatus::Reading;
        let is_sent_by_person = is_reading && !is_autoplaying();
        if !is_sent_by_person {
            return;
        }
        let timer = start_timeout(
            move || session.act(RunAction::Planned),
            u64::try_from(TRAY_READ_MS).unwrap_or_default(),
        );
        on_cleanup(move || timer.clear());
    });
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[60rem]",
            section { class: "px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                div { class: "mx-auto flex max-w-6xl flex-col gap-10",
                    header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-4",
                        div { class: "flex max-w-2xl flex-col gap-3",
                            p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                                ListChecksIcon { class: "size-4" }
                                "{SECTION.label}"
                            }
                            h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                                "{SECTION.title}"
                            }
                            p { class: "text-muted-foreground text-base text-pretty",
                                "{SECTION.lead}"
                            }
                        }
                        div { class: "flex flex-wrap items-center gap-2",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| restart(),
                                label: "Replay",
                            }
                            Badge { variant: BadgeVariant::Secondary, "{SECTION.figures}" }
                        }
                    }
                    ul { class: "grid gap-3 @4xl:grid-cols-6",
                        li { class: "flex @4xl:col-span-3",
                            PromptTile {
                                prompt,
                                tray,
                                is_send_pressed,
                                on_type: move |value: String| session.act(RunAction::Typed { value }),
                                on_send: move |_| session.act(RunAction::Sent),
                            }
                        }
                        li { class: "flex @4xl:col-span-3",
                            PlanTile { steps, done_count: done_count_2 }
                        }
                        li { class: "flex @4xl:col-span-2",
                            ApprovalTile {
                                approval,
                                is_approve_pressed,
                                on_approve: move |_| session.act(RunAction::Approved),
                                on_decline: move |_| session.act(RunAction::Declined),
                            }
                        }
                        li { class: "flex @4xl:col-span-2",
                            ContextTile { percent }
                        }
                        li { class: "flex @4xl:col-span-2",
                            CostTile { cost }
                        }
                    }
                }
            }
            LiveRegion { message: "{message}" }
        }
    }
}
