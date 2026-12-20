use dioxus::prelude::*;
use ndekoui_dioxus::icons::{HistoryIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND_NAME, DAYS, Day, PastSession, day_label_of};

/// The ring is drawn inside the row: the row sits in a box that clips while
/// it arrives.
const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-7 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

fn sessions_of_day(sessions: &[PastSession], day: Day) -> Vec<PastSession> {
    let of_day = sessions.iter().filter(|session| session.day == day);
    of_day.cloned().collect()
}

fn session_id_of(session: &PastSession) -> String {
    session.id.clone()
}

/// One past session, arriving with its height.
#[component]
fn SessionRow(
    session: PastSession,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_ask_again: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = format!("Ask again: {}", session.title);
    let prompt = session.prompt.clone();
    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                aria_label: label,
                onclick: move |_| on_ask_again.call(prompt.clone()),
                class: ROW,
                HistoryIcon { class: "text-muted-foreground size-4 shrink-0" }
                span { class: "min-w-0 flex-1 truncate", "{session.title}" }
            }
        }
    }
}

/// The sessions of one day, a new one arriving at the top.
#[component]
fn DaySection(
    day: Day,
    sessions: Vec<PastSession>,
    motion: PresenceMotion,
    on_ask_again: EventHandler<String>,
) -> Element {
    let of_day = sessions_of_day(&sessions, day);
    let list = use_presence_list(&of_day, session_id_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section { class: "flex flex-col gap-0.5",
            h2 { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                "{day_label_of(day)}"
            }
            ul { class: "flex flex-col",
                for row in rows {
                    SessionRow {
                        key: "{row.key}",
                        session: row.item,
                        presence: row.presence,
                        motion,
                        on_ask_again,
                    }
                }
            }
        }
    }
}

/// A past session puts its prompt back in the field, ready to be sent again
/// or changed first.
#[component]
pub fn SessionSidebar(
    sessions: Vec<PastSession>,
    on_new_session: EventHandler<()>,
    on_ask_again: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    rsx! {
        div { class: "flex min-h-0 w-full flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex h-9 items-center gap-2 px-1.5",
                    CompanyMark { seed: BRAND_NAME, class: "size-6 rounded-md" }
                    span { class: "text-[13px] font-semibold", "{BRAND_NAME}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_new_session.call(()),
                    class: "w-full justify-start",
                    PlusIcon {}
                    "New session"
                }
            }
            nav {
                aria_label: "Recent sessions",
                class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1",
                for day in DAYS {
                    DaySection {
                        key: "{day_label_of(day)}",
                        day,
                        sessions: sessions.clone(),
                        motion,
                        on_ask_again,
                    }
                }
            }
        }
    }
}
