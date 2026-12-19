//! One member as a row of the table surface, on the columns of the card
//! view: who they are, the task they hold with its status, the time tracked
//! today, the estimate, and today's activity folding open under the row.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChartLineIcon, ChevronDownIcon, EllipsisIcon, PlusIcon, ShieldCheckIcon, TrashIcon, XIcon,
};
use ndekoui_leptos::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};

use super::data::{
    ActivityEntry, Member, MemberTask, Role, StatusId, role_label_of, role_of, role_value_of,
};
use super::estimate_field::EstimateField;
use super::member_parts::{
    DurationFigure, IssueTypeGem, PresenceAvatar, StatusChipMenu, TABLE_GRID, TABLE_ROW_HEIGHT,
    format_duration, row_presence_of, total_today_of, worked_today_of,
};

/// What a row can change about its member; the team page runs them.
#[derive(Clone, Copy)]
pub struct MemberActions {
    pub assign_task: Callback<(&'static str, MemberTask)>,
    pub unassign_task: Callback<&'static str>,
    pub change_status: Callback<(&'static str, StatusId)>,
    pub change_estimate: Callback<(&'static str, u32)>,
    pub add_time: Callback<(&'static str, u32)>,
    pub change_role: Callback<(&'static str, Role)>,
    pub remove_member: Callback<&'static str>,
}

const OWN_ROW: &str = "bg-primary/[0.04]";

const CELL: &str = "flex min-w-0 items-center px-4 py-3";

const FIGURE_CELL: &str = "hairline-l border-border hidden justify-center xl:flex";

const ASSIGN_TRIGGER: &str = "hairline-border border-foreground/20 hover:border-foreground/35 text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 data-popup-open:border-foreground/35 inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border-dashed px-2.5 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const TOTAL_BUTTON: &str = "bg-foreground/[0.04] hairline-ring ring-foreground/10 hover:bg-foreground/[0.07] aria-expanded:bg-foreground/[0.07] focus-visible:ring-ring/25 inline-flex h-7 w-fit cursor-pointer items-center gap-1.5 rounded-full px-2.5 text-[13px] font-medium transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const CHEVRON: &str =
    "text-muted-foreground size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

const ACTIVITY_ROW: &str = "grid grid-cols-[1fr_auto] items-center gap-x-4 gap-y-1.5 sm:grid-cols-[minmax(0,1fr)_8rem_4.5rem_2.5rem]";

const ACTIVITY_BAR: &str =
    "bg-primary block h-full rounded-full transition-[width] duration-300 ease-(--ease-out-strong)";

const QUICK_TIME: [u32; 3] = [15, 30, 60];

const ROLES: [Role; 3] = [Role::Manager, Role::Member, Role::Viewer];

const TASK_SWAP_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const TASK_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(6.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-6.0),
        ..Target::NONE
    },
    transition: TASK_SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: TASK_SWAP_TRANSITION,
    exit_delay: 0.0,
};

const TASK_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: TASK_SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: TASK_SWAP_TRANSITION,
    exit_delay: 0.0,
};

const PANEL_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PANEL_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// The spring `AnimatedSize` resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the list follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const PANEL_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(PANEL_IN),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(PANEL_OUT),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const PANEL_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PANEL_IN,
    delay: 0.0,
    exit_transition: PANEL_OUT,
    exit_delay: 0.0,
};

fn task_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return TASK_FADE;
    }
    TASK_SWAP
}

fn panel_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PANEL_FADE;
    }
    PANEL_PRESENCE
}

fn controls_of(is_open: bool, panel_id: &str) -> Option<String> {
    if is_open {
        return Some(panel_id.to_string());
    }
    None
}

/// The share of the day's total `minutes` make, in whole percents.
fn share_of(minutes: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }
    let ratio = f64::from(minutes) / f64::from(total);
    let percent = ratio * 100.0;
    let rounded = percent.round();
    rounded as u32
}

fn quick_time_label_of(minutes: u32) -> String {
    if minutes < 60 {
        return format!("+{minutes}m");
    }
    let hours = minutes / 60;
    format!("+{hours}h")
}

fn swap_key_of(task: &Option<MemberTask>) -> &'static str {
    let Some(task) = task else {
        return "no-task";
    };
    task.id
}

fn task_number_of(member: &Member) -> Option<&'static str> {
    let task = member.task?;
    Some(task.number)
}

/// The status of the task `task_id` while the member still holds it.
fn status_of_task(member: &Member, task_id: &str) -> Option<StatusId> {
    let task = member.task?;
    if task.id != task_id {
        return None;
    }
    Some(task.status)
}

fn minutes_on(member: &Member, task_id: &str) -> Option<u32> {
    let entry = member
        .activity
        .iter()
        .find(|entry| entry.task_id == task_id)?;
    Some(entry.minutes)
}

fn unassign_label_of(task_number: Option<&str>) -> String {
    let number = task_number.unwrap_or_default();
    format!("Unassign {number}")
}

fn add_time_label_of(task_number: Option<&str>) -> String {
    let number = task_number.unwrap_or_default();
    format!("Add time to {number}")
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

fn row_class_of(is_current_user: bool) -> String {
    if is_current_user {
        return cn(&[TABLE_GRID, "bg-card", OWN_ROW]);
    }
    cn(&[TABLE_GRID, "bg-card"])
}

fn role_item_of(role: Role) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=role_value_of(role) close_on_click=true>
            {role_label_of(role)}
        </DropdownMenuRadioItem>
    }
}

/// The menu's roles, drawn anew each time the submenu opens.
fn role_items() -> impl IntoView {
    let items = ROLES.into_iter().map(role_item_of);
    items.collect_view()
}

/// The open tasks, one press away from the member.
#[component]
fn AssignTaskMenu(
    name: &'static str,
    open_tasks: Signal<Vec<MemberTask>>,
    on_assign: Callback<MemberTask>,
) -> impl IntoView {
    let trigger_label = format!("Assign a task to {name}");
    let has_no_open_task = move || open_tasks.with(Vec::is_empty);
    let task_item_of = move |task: MemberTask| {
        let assign = move |_: ev::MouseEvent| on_assign.run(task);
        view! {
            <DropdownMenuItem on_click=assign>
                <IssueTypeGem issue_type=task.issue_type />
                <span class="text-muted-foreground text-xs tabular-nums">{task.number}</span>
                <span class="min-w-0 flex-1 truncate">{task.title}</span>
            </DropdownMenuItem>
        }
    };
    let task_items = move || {
        let tasks = open_tasks.get();
        let items = tasks.into_iter().map(task_item_of);
        items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=trigger_label class=ASSIGN_TRIGGER>
                <PlusIcon class="size-3.5" />
                "Assign task"
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-80">
                <DropdownMenuLabel>"Open tasks"</DropdownMenuLabel>
                <Show when=has_no_open_task>
                    <DropdownMenuItem disabled=true>"No open task left to assign"</DropdownMenuItem>
                </Show>
                {task_items}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// The task the member holds: its kind, number and status chip, then its
/// title. The status follows the member while the task stays theirs.
#[component]
fn AssignedTask(task: MemberTask, member: Signal<Member>, actions: MemberActions) -> impl IntoView {
    let member_id = member.with_untracked(|current| current.id);
    let task_id = task.id;
    let status = Memo::new(move |previous: Option<&StatusId>| {
        let current = member.with(|current| status_of_task(current, task_id));
        let kept = previous.copied().unwrap_or(task.status);
        current.unwrap_or(kept)
    });
    let change_status = Callback::new(move |status: StatusId| {
        actions.change_status.run((member_id, status));
    });
    view! {
        <div class="flex min-w-0 items-center gap-2">
            <IssueTypeGem issue_type=task.issue_type />
            <span class="text-muted-foreground text-xs tabular-nums">{task.number}</span>
            <StatusChipMenu status=status task_number=task.number on_change=change_status />
        </div>
        <p class="line-clamp-2 text-[13px] leading-snug">{task.title}</p>
    }
}

/// A member without a task: a dashed button to assign one.
#[component]
fn NoTask(
    member: Signal<Member>,
    open_tasks: Signal<Vec<MemberTask>>,
    actions: MemberActions,
) -> impl IntoView {
    let member_id = member.with_untracked(|current| current.id);
    let name = member.with_untracked(|current| current.name);
    let assign = Callback::new(move |task: MemberTask| {
        actions.assign_task.run((member_id, task));
    });
    view! {
        <div class="flex items-center gap-3">
            <AssignTaskMenu name=name open_tasks=open_tasks on_assign=assign />
            <span class="text-muted-foreground hidden text-xs sm:inline">"No task in progress"</span>
        </div>
    }
}

/// One face of the task cell, sliding up as the next task takes its place.
#[component]
fn TaskSlot(
    first: Option<MemberTask>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    member: Signal<Member>,
    open_tasks: Signal<Vec<MemberTask>>,
    actions: MemberActions,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let body = match first {
        Some(task) => view! { <AssignedTask task=task member=member actions=actions /> }.into_any(),
        None => view! { <NoTask member=member open_tasks=open_tasks actions=actions /> }.into_any(),
    };
    view! {
        <div
            class="flex min-w-0 flex-col gap-1.5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {body}
        </div>
    }
}

/// The task the member holds, or a way to assign one; the two swap in
/// place.
#[component]
fn TaskCell(
    member: Signal<Member>,
    open_tasks: Signal<Vec<MemberTask>>,
    actions: MemberActions,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || task_swap_of(should_reduce_motion.get()));
    let task = Signal::derive(move || member.with(|current| current.task));
    let slots = use_swap(task, swap_key_of);
    view! {
        <For each=move || slots.rows() key=|row| row.key let:row>
            <TaskSlot
                first=row.item
                presence=row.presence
                motion=variants
                member=member
                open_tasks=open_tasks
                actions=actions
            />
        </For>
    }
}

/// The actions on a member: unassign their task, change their role, remove
/// them.
#[component]
fn MemberMenu(member: Signal<Member>, actions: MemberActions) -> impl IntoView {
    let member_id = member.with_untracked(|current| current.id);
    let name = member.with_untracked(|current| current.name);
    let is_current_user = member.with_untracked(|current| current.is_current_user);
    let task_number = Signal::derive(move || member.with(task_number_of));
    let has_task = move || task_number.get().is_some();
    let unassign_label = move || unassign_label_of(task_number.get());
    let role_value = Signal::derive(move || {
        let role = member.with(|current| current.role);
        let value = role_value_of(role);
        value.to_string()
    });
    let unassign = move |_: ev::MouseEvent| actions.unassign_task.run(member_id);
    let change_role = move |value: String| {
        let Some(role) = role_of(&value) else {
            return;
        };
        actions.change_role.run((member_id, role));
    };
    let remove = move |_: ev::MouseEvent| actions.remove_member.run(member_id);
    let trigger_label = format!("Actions for {name}");
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, "text-muted-foreground"]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=trigger_label class=trigger_class>
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-56">
                <Show when=has_task>
                    <DropdownMenuItem on_click=unassign>
                        <XIcon />
                        {unassign_label}
                    </DropdownMenuItem>
                </Show>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>
                        <ShieldCheckIcon />
                        "Change role"
                    </DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuRadioGroup value=role_value on_value_change=change_role>
                            {role_items()}
                        </DropdownMenuRadioGroup>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    disabled=is_current_user
                    on_click=remove
                >
                    <TrashIcon />
                    "Remove from team"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// One task of the day: its time and its share of the total, the bar
/// growing as time is added.
#[component]
fn ActivityRow(first: ActivityEntry, member: Signal<Member>, total: Signal<u32>) -> impl IntoView {
    let task_id = first.task_id;
    let minutes = Memo::new(move |previous: Option<&u32>| {
        let found = member.with(|current| minutes_on(current, task_id));
        let kept = previous.copied().unwrap_or(first.minutes);
        found.unwrap_or(kept)
    });
    let share = Signal::derive(move || share_of(minutes.get(), total.get()));
    let bar_style = move || {
        let percent = share.get();
        format!("width:{percent}%")
    };
    let share_text = move || {
        let percent = share.get();
        format!("{percent}%")
    };
    view! {
        <li class=ACTIVITY_ROW>
            <span class="flex min-w-0 items-center gap-2 text-[13px]">
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {first.number}
                </span>
                <span class="truncate">{first.title}</span>
            </span>
            <span class="bg-foreground/[0.06] col-span-2 h-1 overflow-hidden rounded-full sm:col-span-1">
                <span style=bar_style class=ACTIVITY_BAR></span>
            </span>
            <DurationFigure
                minutes=minutes
                class="row-start-1 justify-end text-[13px] font-medium sm:row-auto"
            />
            <span class="text-muted-foreground hidden text-right text-xs tabular-nums sm:block">
                {share_text}
            </span>
        </li>
    }
}

/// Today's tasks of the member with their time, and quick buttons that
/// add time to the task they hold.
#[component]
fn ActivityPanel(
    member: Signal<Member>,
    panel_id: String,
    actions: MemberActions,
) -> impl IntoView {
    let member_id = member.with_untracked(|current| current.id);
    let total = Signal::derive(move || member.with(total_today_of));
    let has_activity = move || member.with(|current| !current.activity.is_empty());
    let task_number = Signal::derive(move || member.with(task_number_of));
    let has_task = move || task_number.get().is_some();
    let add_time_label = move || add_time_label_of(task_number.get());
    let entries = move || member.with(|current| current.activity.clone());
    let quick_time_of = move |minutes: u32| {
        let add_time = move |_: ev::MouseEvent| actions.add_time.run((member_id, minutes));
        view! {
            <Button
                variant=ButtonVariant::Secondary
                size=ButtonSize::Sm
                on_click=add_time
                class="tabular-nums"
            >
                {quick_time_label_of(minutes)}
            </Button>
        }
    };
    let quick_times = move || {
        let buttons = QUICK_TIME.into_iter().map(quick_time_of);
        buttons.collect_view()
    };
    let no_activity = || {
        view! { <p class="text-muted-foreground text-[13px]">"No time tracked today"</p> }
    };
    view! {
        <div id=panel_id class="bg-foreground/[0.04] flex flex-col gap-3 px-4 py-3">
            <p class="text-muted-foreground text-xs font-medium">"Today"</p>
            <Show when=has_activity fallback=no_activity>
                <ul class="flex flex-col gap-2.5">
                    <For each=entries key=|entry| entry.task_id let:entry>
                        <ActivityRow first=entry member=member total=total />
                    </For>
                </ul>
            </Show>
            <Show when=has_task>
                <div class="flex flex-wrap items-center gap-2">
                    <span class="text-muted-foreground text-xs">{add_time_label}</span>
                    {quick_times}
                </div>
            </Show>
        </div>
    }
}

/// A phone shows the task under the name, as the task column is hidden.
#[component]
fn PhoneTaskLine(member: Signal<Member>) -> impl IntoView {
    let task = Memo::new(move |_| member.with(|current| current.task));
    move || {
        let Some(task) = task.get() else {
            return view! {
                <p class="text-muted-foreground truncate text-xs md:hidden">"No task in progress"</p>
            }
            .into_any();
        };
        view! {
            <p class="flex min-w-0 items-center gap-1.5 text-xs md:hidden">
                <IssueTypeGem issue_type=task.issue_type class="size-3.5" />
                <span class="text-muted-foreground shrink-0 tabular-nums">{task.number}</span>
                <span class="truncate">{task.title}</span>
            </p>
        }
        .into_any()
    }
}

/// The member's face, name and title.
#[component]
fn NameCell(member: Signal<Member>) -> impl IntoView {
    let first = member.get_untracked();
    let is_manager = move || member.with(|current| current.role == Role::Manager);
    let manager_note = move || is_manager().then_some(" · Manager");
    let you_badge = first.is_current_user.then(|| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                "You"
            </Badge>
        }
    });
    let cell_class = cn(&[CELL, TABLE_ROW_HEIGHT, "gap-3"]);
    view! {
        <div role="cell" class=cell_class>
            <PresenceAvatar name=first.name presence=first.presence />
            <div class="flex min-w-0 flex-col gap-0.5">
                <p class="flex min-w-0 items-center gap-2 text-[13px] font-medium">
                    <span class="truncate">{first.name}</span>
                    {you_badge}
                </p>
                <p class="text-muted-foreground hidden truncate text-xs md:block">
                    {first.title}
                    {manager_note}
                </p>
                <PhoneTaskLine member=member />
            </div>
        </div>
    }
}

/// The day's total, pressed to fold today's activity open.
#[component]
fn TotalPill(
    member: Signal<Member>,
    is_open: RwSignal<bool>,
    panel_id: StoredValue<String>,
) -> impl IntoView {
    let name = member.with_untracked(|current| current.name);
    let total = Signal::derive(move || member.with(total_today_of));
    let activity_label = move || {
        let duration = format_duration(total.get());
        format!("Today’s activity of {name}: {duration}")
    };
    let expanded = move || is_open.get().to_string();
    let controls = move || panel_id.with_value(|id| controls_of(is_open.get(), id));
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let toggle_activity = move |_: ev::MouseEvent| is_open.update(|open| *open = !*open);
    view! {
        <button
            type="button"
            aria-label=activity_label
            aria-expanded=expanded
            aria-controls=controls
            on:click=toggle_activity
            class=TOTAL_BUTTON
        >
            <ChartLineIcon class="text-muted-foreground hidden size-3.5 sm:block" />
            <DurationFigure minutes=total />
            <ChevronDownIcon class=chevron_class />
        </button>
    }
}

/// One member as a row of the table surface, on the columns of the card
/// view.
#[component]
pub fn MemberRow(
    #[prop(into)] member: Signal<Member>,
    presence: PresenceRow,
    #[prop(into)] open_tasks: Signal<Vec<MemberTask>>,
    actions: MemberActions,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let row_presence = use_row_presence(presence, row_motion);
    let panel_motion = Signal::derive(move || panel_presence_of(should_reduce_motion.get()));
    let is_activity_open = RwSignal::new(false);
    let panel = use_presence(is_activity_open, panel_motion);
    let panel_id = StoredValue::new(use_id());
    let member_id = member.with_untracked(|current| current.id);
    let is_current_user = member.with_untracked(|current| current.is_current_user);
    let worked = Signal::derive(move || member.with(worked_today_of));
    let estimate = Signal::derive(move || member.with(|current| current.estimate_minutes));
    let has_task = move || member.with(|current| current.task.is_some());
    let change_estimate = Callback::new(move |minutes: u32| {
        actions.change_estimate.run((member_id, minutes));
    });
    let estimate_field = move || {
        let task_number = member.with_untracked(task_number_of);
        let task_number = task_number.unwrap_or_default();
        view! {
            <EstimateField minutes=estimate task_number=task_number on_change=change_estimate />
        }
    };
    let no_estimate = || {
        view! {
            <span class="text-muted-foreground text-[13px]">
                <span aria-hidden="true">"–"</span>
                <span class="sr-only">"No task"</span>
            </span>
        }
    };
    let activity = move || {
        view! {
            <div
                class="col-span-full overflow-hidden"
                style=move || panel.style()
                node_ref=panel.node()
            >
                <ActivityPanel member=member panel_id=panel_id.get_value() actions=actions />
            </div>
        }
        .into_any()
    };
    let row_class = row_class_of(is_current_user);
    let task_cell_class = cn(&[CELL, "hairline-l border-border hidden md:flex"]);
    let worked_cell_class = cn(&[CELL, FIGURE_CELL]);
    let estimate_cell_class = cn(&[CELL, FIGURE_CELL]);
    let total_cell_class = cn(&[
        CELL,
        "md:hairline-l border-border justify-end px-2 md:justify-center md:px-4",
    ]);
    let menu_cell_class = cn(&[
        CELL,
        "md:hairline-l border-border justify-center px-0 md:px-0",
    ]);
    view! {
        <div
            role="row"
            class=row_class
            style=move || row_presence.style()
            node_ref=row_presence.node()
        >
            <NameCell member=member />
            <div role="cell" class=task_cell_class>
                <TaskCell member=member open_tasks=open_tasks actions=actions />
            </div>
            <div role="cell" class=worked_cell_class>
                <DurationFigure minutes=worked class="text-[13px] font-medium" />
            </div>
            <div role="cell" class=estimate_cell_class>
                <Show when=has_task fallback=no_estimate>
                    {estimate_field}
                </Show>
            </div>
            <div role="cell" class=total_cell_class>
                <TotalPill member=member is_open=is_activity_open panel_id=panel_id />
            </div>
            <div role="cell" class=menu_cell_class>
                <MemberMenu member=member actions=actions />
            </div>
            <Show when=move || panel.is_mounted()>{activity}</Show>
        </div>
    }
}
