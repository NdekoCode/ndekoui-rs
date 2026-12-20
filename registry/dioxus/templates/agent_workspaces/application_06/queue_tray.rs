use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;

use super::session::Outgoing;

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn item_key_of(item: &Outgoing) -> String {
    item.id.to_string()
}

/// Where a message waits in the queue, from 1.
fn position_in(queue: &[Outgoing], id: usize) -> Option<usize> {
    let index = queue.iter().position(|item| item.id == id)?;
    Some(index + 1)
}

/// A message that waits, with its place in the queue. A row that leaves
/// keeps the place it had.
#[component]
fn QueueRow(
    item: Outgoing,
    #[props(!optional)] position: Option<usize>,
    on_remove: EventHandler<usize>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut kept_position = use_signal(|| 1_usize);
    let id = item.id;
    let shown_position = position.unwrap_or(kept_position());
    use_effect(use_reactive!(|position| {
        if let Some(current) = position {
            kept_position.set(current);
        }
    }));
    let label = format!("Remove from the queue: {}", item.text);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-8 items-center gap-2 ps-2 pe-1 text-[13px]",
                span { class: "text-muted-foreground w-3 shrink-0 text-xs tabular-nums",
                    "{shown_position}"
                }
                span { class: "min-w-0 flex-1 truncate", "{item.text}" }
                button {
                    r#type: "button",
                    "aria-label": label,
                    onclick: move |_| on_remove.call(id),
                    class: REMOVE,
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}

/// The messages that wait for the agent to be done, each one removable.
#[component]
pub fn QueueTray(queue: Vec<Outgoing>, on_remove: EventHandler<usize>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&queue, item_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let count = count_of(queue.len(), "message", None);

    rsx! {
        section {
            "aria-label": "Queued messages",
            class: "bg-foreground/[0.04] mb-2 flex flex-col rounded-xl p-1",
            h3 { class: "text-muted-foreground flex items-center gap-1.5 px-2 pt-1 pb-0.5 text-xs",
                "Up next"
                span { class: "tabular-nums", "{count}" }
            }
            ul { class: "flex flex-col",
                for row in rows {
                    QueueRow {
                        key: "{row.key}",
                        position: position_in(&queue, row.item.id),
                        item: row.item.clone(),
                        on_remove,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}
