use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowUpIcon, BookOpenIcon, InboxIcon, MessageSquareIcon, RouteIcon, UsersIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{
    ARRIVING, FILTERS, FeatureRequest, NAV, NavId, NavItem, REQUESTS, RequestStatus, WORKSPACE,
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

fn nav_glyph_of(id: NavId) -> AnyView {
    match id {
        NavId::Inbox => view! { <InboxIcon class="size-4 shrink-0" /> }.into_any(),
        NavId::Requests => view! { <MessageSquareIcon class="size-4 shrink-0" /> }.into_any(),
        NavId::Roadmap => view! { <RouteIcon class="size-4 shrink-0" /> }.into_any(),
        NavId::Changelog => view! { <BookOpenIcon class="size-4 shrink-0" /> }.into_any(),
        NavId::Customers => view! { <UsersIcon class="size-4 shrink-0" /> }.into_any(),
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

fn request_of(requests: &[FeatureRequest], id: &str) -> Option<FeatureRequest> {
    let found = requests.iter().find(|request| request.id == id);
    found.copied()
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

fn nav_row(item: &'static NavItem) -> impl IntoView + use<> {
    let is_active = item.id == ACTIVE_NAV;
    let class = cn(&[NAV_ROW, active_look_of(is_active)]);
    let count = item.count.map(|count| {
        view! { <span class="text-xs tabular-nums">{count}</span> }
    });
    view! {
        <li class=class>
            {nav_glyph_of(item.id)}
            <span class="min-w-0 flex-1 truncate">{item.label}</span>
            {count}
        </li>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let rows = NAV.iter().map(nav_row);
    let rows = rows.collect_view();
    view! {
        <div class="hidden w-44 shrink-0 flex-col gap-4 p-2 @2xl:flex">
            <div class="flex items-center gap-2 px-1.5 pt-1">
                <CompanyMark seed=WORKSPACE.to_string() />
                <span class="truncate text-[13px] font-medium">{WORKSPACE}</span>
            </div>
            <ul class="flex flex-col gap-0.5">{rows}</ul>
        </div>
    }
}

fn filter_chip((index, filter): (usize, &&'static str)) -> impl IntoView + use<> {
    let class = cn(&["rounded-md px-2.5 py-0.5 text-xs", filter_look_of(index)]);
    view! { <span class=class>{*filter}</span> }
}

#[component]
fn ListHeader(count: Signal<f64>) -> impl IntoView {
    let filters = FILTERS.iter().enumerate();
    let filters = filters.map(filter_chip);
    let filters = filters.collect_view();
    view! {
        <div class="flex items-center gap-2 px-4 pt-3.5 pb-2">
            <span class="text-sm font-medium">"Requests"</span>
            <MotionNumber value=count class="text-muted-foreground text-xs" />
            <span class="bg-foreground/[0.05] ms-auto hidden rounded-lg p-0.5 @md:flex">
                {filters}
            </span>
        </div>
    }
}

#[component]
fn RequestRow(request: Signal<FeatureRequest>) -> impl IntoView {
    let votes = Signal::derive(move || f64::from(request.get().votes));
    let title = move || request.get().title;
    let company = Signal::derive(move || request.get().company.to_string());
    let asked_by = move || asked_by_of(&request.get());
    let status_key = Signal::derive(move || {
        let status = status_look_of(request.get().status);
        status.label.to_string()
    });
    let status_chip = move || {
        let status = status_look_of(request.get().status);
        view! { <Chip color=status.color>{status.label}</Chip> }
    };
    view! {
        <div class="flex items-center gap-3 rounded-lg px-2 py-2">
            <span class="keycap-3d flex w-10 shrink-0 flex-col items-center gap-0.5 rounded-lg py-1">
                <ArrowUpIcon class="text-muted-foreground size-3" />
                <MotionNumber value=votes class="text-xs font-medium" />
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="truncate text-[13px] font-medium">{title}</span>
                <span class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs">
                    <CompanyMark seed=company size=CompanyMarkSize::Sm />
                    <span class="truncate">{asked_by}</span>
                </span>
            </span>
            <Swap swap_key=status_key class="shrink-0">
                {status_chip}
            </Swap>
        </div>
    }
}

/// One request of the list, entering at the top and leaving on a restart.
/// It follows its request in the list, and keeps the last one it drew
/// while it leaves.
#[component]
fn RequestItem(
    request: FeatureRequest,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    requests: RwSignal<Vec<FeatureRequest>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = request.id;
    let current = Memo::new(move |last: Option<&FeatureRequest>| {
        let found = requests.with(|all| request_of(all, id));
        let kept = last.copied().unwrap_or(request);
        found.unwrap_or(kept)
    });
    let current = Signal::from(current);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <RequestRow request=current />
        </li>
    }
}

/// The app the hero sells, drawn with the look of our blocks and playing on
/// its own: a request arrives at the top, a vote lands and one request
/// ships. It is a picture, so nothing in it is reachable; the first click
/// on it ends the demonstration.
#[component]
pub fn ProductView() -> impl IntoView {
    let requests = RwSignal::new(REQUESTS.to_vec());
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let start_over = move || requests.set(REQUESTS.to_vec());
    let steps = vec![
        AutoplayStep::new(1800.0, move || requests.update(add_arrival)),
        AutoplayStep::new(1500.0, move || {
            requests.update(|current| add_vote(current, VOTED_ID));
        }),
        AutoplayStep::new(1600.0, move || {
            requests.update(|current| set_status(current, SHIPPED_ID, RequestStatus::Shipped));
        }),
        AutoplayStep::new(1500.0, move || {
            requests.update(|current| add_vote(current, ARRIVING.id));
        }),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<leptos::html::Div>(steps, options);
    let rows = use_presence_list(
        requests,
        |request: &FeatureRequest| request.id,
        PresenceMode::Sync,
    );
    let count = Signal::derive(move || {
        let length = requests.with(Vec::len);
        length as f64
    });
    view! {
        <div node_ref=autoplay.node_ref class="@container">
            <div
                inert=true
                aria-hidden="true"
                class="bg-foreground/[0.025] flex gap-2 rounded-2xl p-2 select-none"
            >
                <Sidebar />
                <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col rounded-[calc(var(--radius-2xl)-0.5rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]">
                    <ListHeader count=count />
                    <ul class="h-[19rem] overflow-hidden mask-b-from-75% px-2 pb-2">
                        <For each=move || rows.rows() key=|row| row.key let:row>
                            <RequestItem
                                request=row.item
                                presence=row.presence
                                motion=presence
                                requests=requests
                            />
                        </For>
                    </ul>
                </div>
            </div>
        </div>
    }
}
