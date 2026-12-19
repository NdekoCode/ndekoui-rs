use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{ApprovalId, agent_of, approval_of};
use super::session::Decision;

const CHECK_PATH: &str = "M5 10.4 8.6 14 15 6.6";

/// `EASE_OUT_STRONG`, as CSS writes it.
const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// `SETTLE`: how long the mark takes to settle, in milliseconds.
const SETTLE_MS: u64 = 300;

/// `DRAW`: how long the check takes to draw, then how long it waits first,
/// in milliseconds.
const DRAW_MS: u64 = 500;
const DRAW_DELAY_MS: u64 = 120;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const COUNT: &str = "bg-foreground/[0.06] text-muted-foreground inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs";

/// Where the calm mark stands in its entrance.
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

fn key_of_approval(approval_id: &ApprovalId) -> ApprovalId {
    *approval_id
}

/// A check that settles in and draws itself once nothing waits.
#[component]
fn CalmMark() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let phase = use_signal(|| Phase::Waiting);
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let Some(mounted) = element() else {
            return;
        };
        let is_waiting = *phase.peek() == Phase::Waiting;
        if !is_waiting {
            return;
        }
        let mut phase = phase;
        spawn(async move {
            // Reading the element makes the page compute its waiting look,
            // so its next look moves from it.
            let _ = mounted.get_client_rect().await;
            phase.set(Phase::Moving);
            let moves_ms = DRAW_DELAY_MS + DRAW_MS;
            timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
        });
    });
    let reduce = should_reduce_motion();
    let current = phase();
    let mark_style = mark_style_of(current, reduce);
    let dash_array = dash_array_of(current, reduce);
    let stroke_style = stroke_style_of(current, reduce);

    rsx! {
        span {
            "aria-hidden": "true",
            style: mark_style,
            class: "bg-success/10 text-success-foreground flex size-10 items-center justify-center rounded-full",
            onmounted: move |event| element.set(Some(event.data())),
            svg { "viewBox": "0 0 20 20", class: "size-5",
                path {
                    "d": CHECK_PATH,
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "1.75",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "pathLength": "1",
                    "stroke-dashoffset": "0",
                    "stroke-dasharray": dash_array,
                    style: stroke_style,
                }
            }
        }
    }
}

/// A request that waits on the person, with its two answers.
#[component]
fn RequestItem(
    approval_id: ApprovalId,
    presence: PresenceRow,
    motion: PresenceMotion,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<(ApprovalId, Decision)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let approval = approval_of(approval_id);
    let agent = agent_of(approval.agent_id);
    let approve_control = format!("approve-{}", approval_id.value());
    let is_approve_pressed = pressed.is_some_and(|control| control == approve_control);
    let approve_class = pressed_solid_of(is_approve_pressed);
    let approve_label = format!("Approve: {}", approval.title);
    let deny_label = format!("Deny: {}", approval.title);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col gap-2.5 px-3 py-2.5 @xl:flex-row @xl:items-center @xl:gap-4",
                div { class: "flex min-w-0 flex-1 items-start gap-3",
                    MeshTile { seed: agent.name, size: MeshTileSize::Lg }
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        p { class: "text-[13px] leading-5 font-medium text-pretty",
                            "{approval.title}"
                        }
                        p { class: "text-muted-foreground text-xs",
                            "{agent.name} · {approval.detail}"
                        }
                    }
                }
                div { class: "flex shrink-0 items-center gap-2 ps-10 @xl:ps-0",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        aria_label: approve_label,
                        onclick: move |_| on_decide.call((approval_id, Decision::Approved)),
                        class: approve_class,
                        "Approve"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        aria_label: deny_label,
                        onclick: move |_| on_decide.call((approval_id, Decision::Denied)),
                        "Deny"
                    }
                }
            }
        }
    }
}

/// The requests that wait on the person, oldest first, and a calm line
/// once none does.
#[component]
pub fn NeedsYou(
    pending: Vec<ApprovalId>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<(ApprovalId, Decision)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let pending_count = pending.len();
    let pending_value = pending_count as f64;
    let is_empty = pending_count == 0;
    let list = use_presence_list(&pending, key_of_approval, PresenceMode::Sync);
    let rows = list.rows();
    let empty = use_presence(is_empty, row_motion);

    rsx! {
        section { aria_label: "Needs you", class: CARD,
            header { class: "flex h-9 items-center gap-2 px-3",
                h2 { class: "text-sm font-medium", "Needs you" }
                span { class: COUNT,
                    MotionNumber { value: pending_value }
                }
            }
            ul { class: "flex flex-col",
                for row in rows {
                    RequestItem {
                        key: "{row.key.value()}",
                        approval_id: row.item,
                        presence: row.presence,
                        motion: row_motion,
                        pressed,
                        on_decide,
                    }
                }
            }
            if empty.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: empty.style(),
                    "data-ndekoui-presence": empty.mark(),
                    onmounted: move |event| empty.on_mounted(event),
                    div { class: "flex items-center gap-3 px-3 pt-1.5 pb-3",
                        CalmMark {}
                        div { class: "flex flex-col gap-0.5",
                            p { class: "text-[13px] font-medium", "Nothing waits on you" }
                            p { class: "text-muted-foreground text-xs",
                                "Agents ask here before they send or change anything"
                            }
                        }
                    }
                }
            }
        }
    }
}
