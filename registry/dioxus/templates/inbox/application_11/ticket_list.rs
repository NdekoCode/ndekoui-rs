use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    TravelGroup, use_layout_slide, use_position_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND, Priority, TICKETS, Ticket, TicketStatus};
use super::session::{TicketLive, live_of};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-1 rounded-lg px-2.5 py-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const GROUP_HEADING: &str =
    "text-muted-foreground flex h-6 items-center gap-1.5 px-2.5 text-xs font-medium";

const BAR_HEIGHTS: [&str; 3] = ["h-1", "h-2", "h-3"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupId {
    Open,
    Solved,
}

#[derive(PartialEq)]
struct Group {
    id: GroupId,
    label: &'static str,
    empty_line: &'static str,
}

static GROUPS: [Group; 2] = [
    Group {
        id: GroupId::Open,
        label: "Open",
        empty_line: "Every ticket is solved",
    },
    Group {
        id: GroupId::Solved,
        label: "Solved",
        empty_line: "Solved tickets land here",
    },
];

fn status_word_of(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "Open",
        TicketStatus::Pending => "Pending",
        TicketStatus::Solved => "Solved",
    }
}

fn status_variant_of(status: TicketStatus) -> BadgeVariant {
    match status {
        TicketStatus::Open => BadgeVariant::Info,
        TicketStatus::Pending => BadgeVariant::Warning,
        TicketStatus::Solved => BadgeVariant::Success,
    }
}

fn status_key_of(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "open",
        TicketStatus::Pending => "pending",
        TicketStatus::Solved => "solved",
    }
}

fn priority_word_of(priority: Priority) -> &'static str {
    match priority {
        Priority::High => "High priority",
        Priority::Normal => "Normal priority",
        Priority::Low => "Low priority",
    }
}

fn priority_bars_of(priority: Priority) -> usize {
    match priority {
        Priority::High => 3,
        Priority::Normal => 2,
        Priority::Low => 1,
    }
}

fn group_of(status: TicketStatus) -> GroupId {
    if status == TicketStatus::Solved {
        return GroupId::Solved;
    }
    GroupId::Open
}

fn bar_tone_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "bg-foreground/70";
    }
    "bg-foreground/15"
}

fn bar_class_of(index: usize, height: &str, filled: usize) -> String {
    let is_filled = index < filled;
    cn(&["w-[3px] rounded-full", height, bar_tone_of(is_filled)])
}

fn current_of(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some("true");
    }
    None
}

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn name_weight_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "font-semibold";
    }
    "font-medium"
}

fn is_row_pressed(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("ticket-{id}");
    pressed == Some(press_key.as_str())
}

/// The tickets of `group`, in the order of `TICKETS`.
fn tickets_in(live: &[TicketLive], group: GroupId) -> Vec<&'static Ticket> {
    let kept = TICKETS.iter().filter(|ticket| {
        let status = live_of(live, ticket.id).status;
        group_of(status) == group
    });
    kept.collect()
}

#[component]
pub fn PriorityBars(priority: Priority) -> Element {
    let filled = priority_bars_of(priority);
    let word = priority_word_of(priority);

    rsx! {
        span { class: "inline-flex shrink-0 items-end gap-0.5",
            for (index, height) in BAR_HEIGHTS.iter().enumerate() {
                span {
                    key: "{height}",
                    "aria-hidden": "true",
                    class: bar_class_of(index, height, filled),
                }
            }
            span { class: "sr-only", "{word}" }
        }
    }
}

#[component]
pub fn StatusBadge(status: TicketStatus) -> Element {
    let word = status_word_of(status);

    rsx! {
        Swap { swap_key: status_key_of(status),
            Badge { variant: status_variant_of(status), "{word}" }
        }
    }
}

/// A ticket that is solved keeps its layout id, so its row travels from
/// Open to Solved.
#[component]
fn TicketRow(
    ticket: &'static Ticket,
    live: TicketLive,
    is_open: bool,
    is_pressed: bool,
    group: TravelGroup,
    on_open: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = spring_of(should_reduce_motion());
    let row_group = group.part(ticket.id);
    let moved = use_position_travel(row_group, travel);
    let tone = row_tone_of(is_open);
    let press = pressed_quiet_of(is_pressed);
    let row_class = cn(&[ROW, tone, press]);
    let weight = name_weight_of(live.is_unread);
    let name_class = cn(&["min-w-0 flex-1 truncate text-[13px]", weight]);

    rsx! {
        li {
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            button {
                r#type: "button",
                "aria-current": current_of(is_open),
                onclick: move |_| on_open.call(ticket.id),
                class: row_class,
                span { class: "flex items-center gap-2",
                    if live.is_unread {
                        span { class: "bg-primary size-1.5 shrink-0 rounded-full",
                            span { class: "sr-only", "Unread" }
                        }
                    }
                    span { class: name_class, "{ticket.customer.name}" }
                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                        "{ticket.received_ago}"
                    }
                }
                span { class: "text-muted-foreground truncate text-xs", "{ticket.subject}" }
                span { class: "flex items-center gap-2 pt-0.5",
                    StatusBadge { status: live.status }
                    PriorityBars { priority: ticket.priority }
                }
            }
        }
    }
}

/// A group slides its heading and its rows when the tickets change places.
#[component]
fn TicketGroup(
    group: &'static Group,
    placement: String,
    travel_group: TravelGroup,
    live: Vec<TicketLive>,
    #[props(!optional)] open_id: Option<&'static str>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let slide = use_layout_slide();
    slide.follow(&placement, &travel, reduce);
    let tickets = tickets_in(&live, group.id);
    let count = tickets.len() as f64;
    let is_empty = tickets.is_empty();

    rsx! {
        section { class: "flex flex-col gap-1",
            h2 {
                "data-ndekoui-slide-item": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                class: GROUP_HEADING,
                "{group.label}"
                MotionNumber { value: count }
            }
            ul {
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                class: "flex flex-col gap-px",
                for ticket in tickets {
                    TicketRow {
                        key: "{ticket.id}",
                        ticket,
                        live: live_of(&live, ticket.id),
                        is_open: open_id == Some(ticket.id),
                        is_pressed: is_row_pressed(pressed, ticket.id),
                        group: travel_group,
                        on_open,
                    }
                }
            }
            if is_empty {
                p { class: "text-muted-foreground px-2.5 text-xs", "{group.empty_line}" }
            }
        }
    }
}

/// The tickets in two groups, Open and Solved. When a ticket is solved,
/// its row travels to Solved and the others slide to their new places.
#[component]
pub fn TicketList(
    live: Vec<TicketLive>,
    #[props(!optional)] open_id: Option<&'static str>,
    /// Which group every ticket sits in.
    placement: String,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
) -> Element {
    let travel_group = use_travel_group();

    rsx! {
        div { class: "flex min-h-0 w-full flex-col gap-3",
            div { class: "flex h-9 shrink-0 items-center gap-2 px-1.5",
                CompanyMark { seed: BRAND.name, class: "size-6 rounded-md" }
                span { class: "text-[13px] font-semibold", "{BRAND.name}" }
                span { class: "text-muted-foreground text-xs", "{BRAND.desk}" }
            }
            nav {
                "aria-label": "Tickets",
                class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1",
                for group in GROUPS.iter() {
                    TicketGroup {
                        key: "{group.label}",
                        group,
                        placement: placement.clone(),
                        travel_group,
                        live: live.clone(),
                        open_id,
                        pressed,
                        on_open,
                    }
                }
            }
        }
    }
}
