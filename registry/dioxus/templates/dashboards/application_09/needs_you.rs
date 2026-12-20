use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{RequestId, request_of};
use super::request_row::RequestRow;
use super::session::Decision;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate flex flex-col rounded-xl pt-4 pb-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none";

fn key_of_request(request_id: &RequestId) -> RequestId {
    *request_id
}

/// A waiting request's row, sliding open as it comes and closed as it is
/// answered.
#[component]
fn RequestItem(
    request_id: RequestId,
    presence: PresenceRow,
    motion: PresenceMotion,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let request = request_of(request_id);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            RequestRow { request, pressed, on_decide }
        }
    }
}

/// The one live surface of the page: agents that wait on a person, in the
/// hue of waiting.
#[component]
pub fn NeedsYou(
    pending: Vec<RequestId>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
) -> Element {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let has_pending = !pending.is_empty();
    let list = use_presence_list(&pending, key_of_request, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section {
            "data-needs-you": "true",
            tabindex: "-1",
            "aria-labelledby": "{title_id}",
            class: CARD,
            Wash { color: "var(--warning)", is_shown: has_pending }
            div { class: "flex flex-col gap-0.5 px-4 pb-2",
                h2 { id: "{title_id}", class: "text-sm font-medium", "Needs you" }
                p { class: "text-muted-foreground text-xs text-pretty",
                    "Agents ask here before they send, pay or delete."
                }
            }
            ul { "aria-labelledby": "{title_id}", class: "flex flex-col",
                for row in rows {
                    RequestItem {
                        key: "{row.key.value()}",
                        request_id: row.item,
                        presence: row.presence,
                        motion: row_motion,
                        pressed,
                        on_decide,
                    }
                }
            }
            Fold { open: !has_pending,
                p { class: "flex items-center gap-2.5 px-4 py-3 text-[13px]",
                    DrawnCheck {
                        tone: DrawnCheckTone::Success,
                        entrance: DrawnCheckEntrance::DrawInView,
                    }
                    "Nothing waits on you."
                }
            }
        }
    }
}
