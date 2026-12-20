use leptos::prelude::*;
use ndekoui_leptos::motion::{
    LayoutSlide, TravelGroup, use_layout_slide, use_position_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

fn bar_of(index: usize, height: &'static str, filled: usize) -> impl IntoView {
    let is_filled = index < filled;
    let class = cn(&["w-[3px] rounded-full", height, bar_tone_of(is_filled)]);
    view! { <span aria-hidden="true" class=class></span> }
}

#[component]
pub fn PriorityBars(priority: Priority) -> impl IntoView {
    let filled = priority_bars_of(priority);
    let bars = BAR_HEIGHTS.iter().enumerate();
    let bars = bars.map(|(index, height)| bar_of(index, height, filled));
    let bars = bars.collect_view();

    view! {
        <span class="inline-flex shrink-0 items-end gap-0.5">
            {bars}
            <span class="sr-only">{priority_word_of(priority)}</span>
        </span>
    }
}

fn status_badge_of(status: TicketStatus) -> impl IntoView {
    view! { <Badge variant=status_variant_of(status)>{status_word_of(status)}</Badge> }
}

#[component]
pub fn StatusBadge(#[prop(into)] status: Signal<TicketStatus>) -> impl IntoView {
    let swap_key = Signal::derive(move || {
        let key = status_key_of(status.get());
        key.to_string()
    });

    view! { <Swap swap_key=swap_key>{status_badge_of(status.get_untracked())}</Swap> }
}

/// A ticket that is solved keeps its layout id, so its row travels from
/// Open to Solved.
#[component]
fn TicketRow(
    ticket: &'static Ticket,
    #[prop(into)] live: Signal<TicketLive>,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    group: TravelGroup,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let row_group = group.part(ticket.id);
    let moved = use_position_travel(row_group, travel);
    let is_unread = Memo::new(move |_| live.with(|live| live.is_unread));
    let status = Signal::derive(move || live.with(|live| live.status));
    let current = move || current_of(is_open.get());
    let row_class = move || {
        let tone = row_tone_of(is_open.get());
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[ROW, tone, press])
    };
    let name_class = move || {
        let weight = name_weight_of(is_unread.get());
        cn(&["min-w-0 flex-1 truncate text-[13px]", weight])
    };
    let open = move |_| on_open.run(ticket.id);

    view! {
        <li node_ref=moved.node()>
            <button type="button" aria-current=current on:click=open class=row_class>
                <span class="flex items-center gap-2">
                    <Show when=move || is_unread.get()>
                        <span class="bg-primary size-1.5 shrink-0 rounded-full">
                            <span class="sr-only">"Unread"</span>
                        </span>
                    </Show>
                    <span class=name_class>{ticket.customer.name}</span>
                    <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                        {ticket.received_ago}
                    </span>
                </span>
                <span class="text-muted-foreground truncate text-xs">{ticket.subject}</span>
                <span class="flex items-center gap-2 pt-0.5">
                    <StatusBadge status=status />
                    <PriorityBars priority=ticket.priority />
                </span>
            </button>
        </li>
    }
}

#[component]
fn TicketGroup(
    group: &'static Group,
    /// Slides the heading and the rows when the tickets change places.
    slide: LayoutSlide,
    travel_group: TravelGroup,
    #[prop(into)] live: Signal<Vec<TicketLive>>,
    #[prop(into)] open_id: Signal<Option<&'static str>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let tickets = Memo::new(move |_| live.with(|live| tickets_in(live, group.id)));
    let count = Signal::derive(move || {
        let count = tickets.with(Vec::len);
        count as f64
    });
    let is_empty = move || tickets.with(Vec::is_empty);
    let row = move |ticket: &'static Ticket| {
        let id = ticket.id;
        let row_live = Signal::derive(move || live.with(|live| live_of(live, id)));
        let is_open = Signal::derive(move || open_id.get() == Some(id));
        let is_pressed = Signal::derive(move || is_row_pressed(pressed.get(), id));
        view! {
            <TicketRow
                ticket=ticket
                live=row_live
                is_open=is_open
                is_pressed=is_pressed
                group=travel_group
                on_open=on_open
            />
        }
    };

    view! {
        <section class="flex flex-col gap-1">
            <h2 node_ref=slide.item() class=GROUP_HEADING>
                {group.label}
                <MotionNumber value=count />
            </h2>
            <ul node_ref=slide.node() class="flex flex-col gap-px">
                <For each=move || tickets.get() key=|ticket| ticket.id children=row />
            </ul>
            <Show when=is_empty>
                <p class="text-muted-foreground px-2.5 text-xs">{group.empty_line}</p>
            </Show>
        </section>
    }
}

/// The tickets in two groups, Open and Solved. When a ticket is solved,
/// the rows and headings are measured before the page shows it, then its
/// row travels to Solved and the others slide to their new places.
#[component]
pub fn TicketList(
    #[prop(into)] live: Signal<Vec<TicketLive>>,
    #[prop(into)] open_id: Signal<Option<&'static str>>,
    /// Which group every ticket sits in.
    #[prop(into)]
    placement: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let travel_group = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let slides: [LayoutSlide; 2] = std::array::from_fn(|_| use_layout_slide());
    let shown = RwSignal::new(live.get_untracked());
    let first_placement = placement.get_untracked();
    let drawn_placement = StoredValue::new(first_placement);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let next = live.get();
        let next_placement = placement.get();
        let is_new_placement = drawn_placement.with_value(|drawn| *drawn != next_placement);
        if is_new_placement {
            let reduce = should_reduce_motion.get_untracked();
            let spring = spring_of(reduce);
            for slide in slides {
                slide.slide_on_change(spring, reduce);
            }
            drawn_placement.set_value(next_placement);
        }
        shown.set(next);
    });

    view! {
        <div class="flex min-h-0 w-full flex-col gap-3">
            <div class="flex h-9 shrink-0 items-center gap-2 px-1.5">
                <CompanyMark seed=BRAND.name class="size-6 rounded-md" />
                <span class="text-[13px] font-semibold">{BRAND.name}</span>
                <span class="text-muted-foreground text-xs">{BRAND.desk}</span>
            </div>
            <nav
                aria-label="Tickets"
                class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1"
            >
                <TicketGroup
                    group=&GROUPS[0]
                    slide=slides[0]
                    travel_group=travel_group
                    live=shown
                    open_id=open_id
                    pressed=pressed
                    on_open=on_open
                />
                <TicketGroup
                    group=&GROUPS[1]
                    slide=slides[1]
                    travel_group=travel_group
                    live=shown
                    open_id=open_id
                    pressed=pressed
                    on_open=on_open
                />
            </nav>
        </div>
    }
}
