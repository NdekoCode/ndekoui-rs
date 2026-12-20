use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowUpIcon, BookOpenIcon, InboxIcon, MessageSquareIcon, RouteIcon, UsersIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{
    ARRIVING, FILTERS, FeatureRequest, NAV, NavId, REQUESTS, RequestStatus, WORKSPACE,
};

struct StatusLook {
    label: &'static str,
    color: &'static str,
}

const ACTIVE_NAV: NavId = NavId::Requests;

const LOOP_AFTER_MS: f64 = 3200.0;

const NAV_ROW: &str =
    "text-muted-foreground flex h-7 items-center gap-2 rounded-md px-2 text-[13px]";

const ACTIVE_NAV_LOOK: &str = "bg-foreground/[0.06] text-foreground";

const FIRST_FILTER_LOOK: &str =
    "bg-card text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.08)] dark:bg-foreground/[0.09]";

const VOTED_ID: &str = "csv";

const SHIPPED_ID: &str = "dark";

fn status_look_of(status: RequestStatus) -> StatusLook {
    match status {
        RequestStatus::Open => StatusLook {
            label: "Open",
            color: "var(--muted-foreground)",
        },
        RequestStatus::Planned => StatusLook {
            label: "Planned",
            color: "var(--info)",
        },
        RequestStatus::Building => StatusLook {
            label: "In progress",
            color: "var(--warning)",
        },
        RequestStatus::Shipped => StatusLook {
            label: "Shipped",
            color: "var(--success)",
        },
    }
}

fn nav_glyph_of(id: NavId) -> Element {
    match id {
        NavId::Inbox => rsx! {
            InboxIcon { class: "size-4 shrink-0" }
        },
        NavId::Requests => rsx! {
            MessageSquareIcon { class: "size-4 shrink-0" }
        },
        NavId::Roadmap => rsx! {
            RouteIcon { class: "size-4 shrink-0" }
        },
        NavId::Changelog => rsx! {
            BookOpenIcon { class: "size-4 shrink-0" }
        },
        NavId::Customers => rsx! {
            UsersIcon { class: "size-4 shrink-0" }
        },
    }
}

fn asked_by_of(request: &FeatureRequest) -> String {
    if request.others == 0 {
        return request.company.to_string();
    }
    let others = count_of(request.others, "other", None);
    format!("{} and {others}", request.company)
}

fn add_arrival(requests: &mut Vec<FeatureRequest>) {
    let is_here = requests.iter().any(|request| request.id == ARRIVING.id);
    if is_here {
        return;
    }
    requests.insert(0, ARRIVING);
}

/// A vote is one more customer asking, so the line of who asked counts
/// them too.
fn add_vote(requests: &mut [FeatureRequest], id: &str) {
    let found = requests.iter_mut().find(|request| request.id == id);
    let Some(request) = found else {
        return;
    };
    request.votes += 1;
    request.others += 1;
}

fn set_status(requests: &mut [FeatureRequest], id: &str, status: RequestStatus) {
    let found = requests.iter_mut().find(|request| request.id == id);
    let Some(request) = found else {
        return;
    };
    request.status = status;
}

fn active_look_of(is_active: bool) -> &'static str {
    if is_active {
        return ACTIVE_NAV_LOOK;
    }
    ""
}

fn filter_look_of(index: usize) -> &'static str {
    if index == 0 {
        return FIRST_FILTER_LOOK;
    }
    "text-muted-foreground"
}

fn nav_class_of(id: NavId) -> String {
    let is_active = id == ACTIVE_NAV;
    cn(&[NAV_ROW, active_look_of(is_active)])
}

fn filter_class_of(index: usize) -> String {
    cn(&["rounded-md px-2.5 py-0.5 text-xs", filter_look_of(index)])
}

#[component]
fn Sidebar() -> Element {
    rsx! {
        div { class: "hidden w-44 shrink-0 flex-col gap-4 p-2 @2xl:flex",
            div { class: "flex items-center gap-2 px-1.5 pt-1",
                CompanyMark { seed: WORKSPACE }
                span { class: "truncate text-[13px] font-medium", "{WORKSPACE}" }
            }
            ul { class: "flex flex-col gap-0.5",
                for item in NAV.iter() {
                    li { key: "{item.label}", class: nav_class_of(item.id),
                        {nav_glyph_of(item.id)}
                        span { class: "min-w-0 flex-1 truncate", "{item.label}" }
                        if let Some(count) = item.count {
                            span { class: "text-xs tabular-nums", "{count}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ListHeader(count: f64) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 px-4 pt-3.5 pb-2",
            span { class: "text-sm font-medium", "Requests" }
            MotionNumber { value: count, class: "text-muted-foreground text-xs" }
            span { class: "bg-foreground/[0.05] ms-auto hidden rounded-lg p-0.5 @md:flex",
                for (index, filter) in FILTERS.iter().enumerate() {
                    span { key: "{filter}", class: filter_class_of(index), "{filter}" }
                }
            }
        }
    }
}

#[component]
fn RequestRow(request: FeatureRequest) -> Element {
    let status = status_look_of(request.status);
    let asked_by = asked_by_of(&request);
    let votes = f64::from(request.votes);
    rsx! {
        div { class: "flex items-center gap-3 rounded-lg px-2 py-2",
            span { class: "keycap-3d flex w-10 shrink-0 flex-col items-center gap-0.5 rounded-lg py-1",
                ArrowUpIcon { class: "text-muted-foreground size-3" }
                MotionNumber { value: votes, class: "text-xs font-medium" }
            }
            span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "truncate text-[13px] font-medium", "{request.title}" }
                span { class: "text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs",
                    CompanyMark { seed: request.company, size: CompanyMarkSize::Sm }
                    span { class: "truncate", "{asked_by}" }
                }
            }
            Swap { swap_key: status.label, class: "shrink-0",
                Chip { color: status.color, "{status.label}" }
            }
        }
    }
}

/// One request of the list, entering at the top and leaving on a restart.
#[component]
fn RequestItem(request: FeatureRequest, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            RequestRow { request }
        }
    }
}

/// The app the hero sells, drawn with the look of our blocks and playing on
/// its own: a request arrives at the top, a vote lands and one request
/// ships. It is a picture, so nothing in it is reachable; the first click
/// on it ends the demonstration.
#[component]
pub fn ProductView() -> Element {
    let mut requests = use_signal(|| REQUESTS.to_vec());
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = row_presence_of(should_reduce_motion());
    let start_over = move || requests.set(REQUESTS.to_vec());
    let steps = vec![
        AutoplayStep::new(1800.0, move || requests.with_mut(add_arrival)),
        AutoplayStep::new(1500.0, move || {
            requests.with_mut(|current| add_vote(current, VOTED_ID));
        }),
        AutoplayStep::new(1600.0, move || {
            requests.with_mut(|current| set_status(current, SHIPPED_ID, RequestStatus::Shipped));
        }),
        AutoplayStep::new(1500.0, move || {
            requests.with_mut(|current| add_vote(current, ARRIVING.id));
        }),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let current = requests();
    let list = use_presence_list(
        &current,
        |request: &FeatureRequest| request.id,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let count = current.len() as f64;
    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "@container",
            div {
                inert: true,
                "aria-hidden": "true",
                class: "bg-foreground/[0.025] flex gap-2 rounded-2xl p-2 select-none",
                Sidebar {}
                div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col rounded-[calc(var(--radius-2xl)-0.5rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]",
                    ListHeader { count }
                    ul { class: "h-[19rem] overflow-hidden mask-b-from-75% px-2 pb-2",
                        for row in rows {
                            RequestItem {
                                key: "{row.key}",
                                request: row.item,
                                presence: row.presence,
                                motion: presence,
                            }
                        }
                    }
                }
            }
        }
    }
}
