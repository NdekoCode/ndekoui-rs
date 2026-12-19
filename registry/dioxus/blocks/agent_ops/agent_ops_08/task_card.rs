use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, EllipsisIcon};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::use_id;

use super::data::{AgentId, LANES, Lane, LaneId, agent_of};
use super::session::Task;
use crate::components::lib::agent_run::{Timespan, format_cost, series_color_of};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTile;

pub const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.04]";

const MENU_TRIGGER: &str = "text-muted-foreground -my-1 ms-auto -me-1 size-6";

const APPROVAL: &str = "bg-warning/10 flex flex-col gap-2 rounded-md p-2.5 transition-opacity duration-300 starting:opacity-0";

/// Focuses the field whose id it receives, once the page has unfolded it.
const FOCUS_FIELD: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  document.getElementById(id)?.focus();
});
"#;

fn sent_back_line_of(note: &str) -> String {
    if note.is_empty() {
        return "Sent back by you".to_string();
    }
    format!("Sent back by you: {note}")
}

fn timespan_of(task: &Task) -> Timespan {
    Timespan {
        started_at: Some(task.started_at),
        ended_at: task.ended_at,
    }
}

fn other_lanes_of(lane: LaneId) -> Vec<&'static Lane> {
    let others = LANES.iter().filter(|candidate| candidate.id != lane);
    others.collect()
}

fn dragging_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

pub fn card_class_of(is_dragging: bool) -> String {
    cn(&[CARD_SURFACE, dragging_class_of(is_dragging)])
}

fn focus_field(id: &str) {
    let script = document::eval(FOCUS_FIELD);
    let _ = script.send(id);
}

fn run_approve(on_approve: Option<EventHandler<&'static str>>, task_id: &'static str) {
    let Some(on_approve) = on_approve else {
        return;
    };
    on_approve.call(task_id);
}

fn run_move(
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
    task_id: &'static str,
    lane: LaneId,
) {
    let Some(on_move) = on_move else {
        return;
    };
    on_move.call((task_id, lane));
}

#[component]
fn AgentChip(agent_id: AgentId) -> Element {
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    rsx! {
        span { class: "flex min-w-0 items-center gap-1.5 text-xs font-medium",
            MeshTile { seed: agent.name, color }
            span { class: "truncate", "{agent.name}" }
        }
    }
}

/// What the agent asks a person to approve, with a way to send it back
/// with a note.
#[component]
fn Approval(
    task_id: &'static str,
    request: &'static str,
    is_approve_pressed: bool,
    on_approve: Option<EventHandler<&'static str>>,
    on_send_back: Option<EventHandler<(&'static str, String)>>,
) -> Element {
    let note_id = use_id();
    let mut is_asking = use_signal(|| false);
    let mut note = use_signal(String::new);
    let approve_class = pressed_solid_of(is_approve_pressed);
    let field_id = note_id.clone();
    // The buttons leave when the field unfolds, so the focus goes to the
    // field.
    let ask = move |_| {
        is_asking.set(true);
        focus_field(&field_id);
    };
    let send_back = move |event: FormEvent| {
        event.prevent_default();
        let Some(on_send_back) = on_send_back else {
            return;
        };
        let text = note();
        let trimmed = text.trim();
        let note_text = trimmed.to_string();
        on_send_back.call((task_id, note_text));
    };
    rsx! {
        div { class: APPROVAL,
            p { class: "text-xs leading-5", "{request}" }
            if !is_asking() {
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| run_approve(on_approve, task_id),
                        class: approve_class,
                        "Approve"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: ask,
                        "Request changes"
                    }
                }
            }
            Fold { open: is_asking(),
                form { onsubmit: send_back, class: "flex flex-col gap-2",
                    label { r#for: note_id.clone(), class: "sr-only", "What should change" }
                    Input {
                        id: note_id.clone(),
                        size: ControlSize::Sm,
                        autocomplete: "off",
                        placeholder: "What should change?",
                        value: note(),
                        on_value_change: move |value: String| note.set(value),
                    }
                    div { class: "flex items-center gap-2",
                        Button { r#type: "submit", size: ButtonSize::Sm, "Send back" }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| is_asking.set(false),
                            "Cancel"
                        }
                    }
                }
            }
        }
    }
}

/// The menu that moves a card to another lane without dragging it.
#[component]
fn CardMenu(
    task_id: &'static str,
    title: &'static str,
    lane: LaneId,
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
) -> Element {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&variant_classes, MENU_TRIGGER]);
    let label = format!("Move {title}");
    let targets = other_lanes_of(lane);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: trigger_class,
                "data-card-menu": task_id,
                "aria-label": label,
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "min-w-44",
                for target in targets {
                    DropdownMenuItem {
                        key: "{target.id.value()}",
                        onclick: move |_| run_move(on_move, task_id, target.id),
                        "Move to {target.label}"
                    }
                }
            }
        }
    }
}

/// What a card shows: its agent, its title, the time and money it took,
/// and the approval it waits on. The copy under the pointer shows the task
/// and nothing to press.
#[component]
pub fn TaskCardBody(
    task: Task,
    pressed: Option<&'static str>,
    #[props(default)] is_overlay: bool,
    on_approve: Option<EventHandler<&'static str>>,
    on_send_back: Option<EventHandler<(&'static str, String)>>,
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
) -> Element {
    let is_running = task.lane == LaneId::Running;
    let is_in_review = task.lane == LaneId::Review;
    let shows_approval = is_in_review && !is_overlay;
    let shows_approved = task.lane == LaneId::Done && task.was_approved;
    let sent_note = task.note.as_deref();
    let note_line = sent_note.map(sent_back_line_of);
    let cost = format_cost(task.cost_usd);
    let timespan = timespan_of(&task);
    let approve_key = format!("approve-{}", task.id);
    let is_approve_pressed = pressed == Some(approve_key.as_str());
    rsx! {
        div { class: "flex flex-col gap-2 p-2.5",
            div { class: "flex items-center gap-2",
                AgentChip { agent_id: task.agent_id }
                if !is_overlay {
                    CardMenu {
                        task_id: task.id,
                        title: task.title,
                        lane: task.lane,
                        on_move,
                    }
                }
            }
            p { class: "text-[13px] leading-5 font-medium text-pretty", "{task.title}" }
            if let Some(line) = note_line {
                p { class: "text-muted-foreground text-xs leading-5", "{line}" }
            }
            p { class: "text-muted-foreground flex items-center gap-2 text-xs",
                LiveDuration { item: timespan, is_running }
                span { "aria-hidden": "true", "·" }
                span { class: "tabular-nums", "{cost}" }
                if shows_approved {
                    span { class: "ms-auto flex items-center gap-1",
                        CheckIcon { class: "text-success-foreground size-3.5" }
                        "Approved by you"
                    }
                }
            }
            if shows_approval {
                Approval {
                    task_id: task.id,
                    request: task.request,
                    is_approve_pressed,
                    on_approve,
                    on_send_back,
                }
            }
        }
    }
}
