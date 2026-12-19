use dioxus::prelude::*;
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{WAITING, Waiting, WaitingId};

fn tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-60";
    }
    ""
}

fn waiting_variant_of(waiting: usize) -> BadgeVariant {
    if waiting == 0 {
        return BadgeVariant::Secondary;
    }
    BadgeVariant::Warning
}

fn state_key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "open"
}

fn arrived_rows_of(arrived: usize) -> Vec<Waiting> {
    let shown = arrived.min(WAITING.len());
    WAITING[..shown].to_vec()
}

fn is_listed_in(arrived: usize, id: WaitingId) -> bool {
    let rows = arrived_rows_of(arrived);
    rows.iter().any(|row| row.id == id)
}

/// One agent waiting for the person: who, for how long and what it asks,
/// with the action that answers it, swapped for a drawn check once done.
#[component]
fn WaitingRow(
    waiting: Waiting,
    presence: PresenceRow,
    is_listed: bool,
    is_done: bool,
    is_pressed: bool,
    on_act: EventHandler<WaitingId>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    // A row that is leaving keeps what it showed last, as React's leaving
    // element keeps its last props.
    let mut kept = use_hook(|| CopyValue::new(is_done));
    if is_listed {
        kept.set(is_done);
    }
    let shown_done = kept.cloned();
    let text_class = cn(&[
        "flex min-w-0 flex-1 flex-col gap-0.5 transition-opacity duration-200",
        tone_of(shown_done),
    ]);
    let id = waiting.id;
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-3 gap-y-2 px-1 py-2.5 @md:grid-cols-[auto_minmax(0,1fr)_auto]",
                MeshTile {
                    seed: waiting.agent,
                    color: series_color_of(waiting.series),
                    size: MeshTileSize::Lg,
                }
                div { class: text_class,
                    p { class: "flex items-baseline gap-2 text-[13px] font-medium",
                        "{waiting.agent}"
                        span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                            "{waiting.waited}"
                        }
                    }
                    p { class: "text-muted-foreground text-xs text-pretty", "{waiting.ask}" }
                }
                Swap {
                    swap_key: state_key_of(shown_done),
                    class: "col-start-2 justify-self-start @md:col-start-auto @md:justify-self-end",
                    if !shown_done {
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| on_act.call(id),
                            class: pressed_quiet_of(is_pressed),
                            "{waiting.action}"
                        }
                    }
                    if shown_done {
                        span { class: "text-success-foreground flex items-center gap-1.5 text-xs font-medium",
                            DrawnCheck {
                                tone: DrawnCheckTone::Success,
                                entrance: DrawnCheckEntrance::Draw,
                            }
                            "{waiting.done}"
                        }
                    }
                }
            }
        }
    }
}

/// The agents that stopped to ask for the person, in the order they
/// arrived, with how many still wait.
#[component]
pub fn NeedsYou(
    arrived: usize,
    resolved: Vec<WaitingId>,
    waiting: usize,
    #[props(!optional)] pressed: Option<&'static str>,
    on_act: EventHandler<WaitingId>,
) -> Element {
    let rows = arrived_rows_of(arrived);
    let list = use_presence_list(&rows, |row: &Waiting| row.id.key(), PresenceMode::Sync);
    let shown = list.rows();
    let variant = waiting_variant_of(waiting);
    let count = waiting as f64;
    let is_nobody_waiting = waiting == 0;
    rsx! {
        section {
            aria_label: "Agents that need you",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-5",
            header { class: "flex items-center justify-between gap-3",
                h2 { class: "text-sm font-medium", "Needs you" }
                Badge { variant,
                    MotionNumber { value: count }
                    "waiting"
                }
            }
            ul { class: "flex flex-col",
                for row in shown {
                    WaitingRow {
                        key: "{row.key}",
                        waiting: row.item,
                        presence: row.presence,
                        is_listed: is_listed_in(arrived, row.item.id),
                        is_done: resolved.contains(&row.item.id),
                        is_pressed: pressed == Some(row.item.id.press()),
                        on_act,
                    }
                }
            }
            if is_nobody_waiting {
                p { class: "text-muted-foreground py-6 text-center text-[13px]",
                    "Nothing is waiting on you"
                }
            }
        }
    }
}
