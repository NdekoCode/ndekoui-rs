//! One member as a row of the table surface, on the columns of the card
//! view: who they are, the task they hold with its status, the time tracked
//! today, the estimate, and today's activity folding open under the row.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChartLineIcon, ChevronDownIcon, EllipsisIcon, PlusIcon, ShieldCheckIcon, TrashIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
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
#[derive(Clone, Copy, PartialEq)]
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

fn manager_note_of(role: Role) -> &'static str {
    if role == Role::Manager {
        return " · Manager";
    }
    ""
}

/// The open tasks, one press away from the member.
#[component]
fn AssignTaskMenu(
    name: &'static str,
    open_tasks: Vec<MemberTask>,
    on_assign: EventHandler<MemberTask>,
) -> Element {
    let trigger_label = format!("Assign a task to {name}");
    let has_no_open_task = open_tasks.is_empty();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: trigger_label, class: ASSIGN_TRIGGER,
                PlusIcon { class: "size-3.5" }
                "Assign task"
            }
            DropdownMenuContent { class: "w-80",
                DropdownMenuLabel { "Open tasks" }
                if has_no_open_task {
                    DropdownMenuItem { disabled: true, "No open task left to assign" }
                }
                for task in open_tasks {
                    DropdownMenuItem {
                        key: "{task.id}",
                        onclick: move |_| on_assign.call(task),
                        IssueTypeGem { issue_type: task.issue_type }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{task.number}" }
                        span { class: "min-w-0 flex-1 truncate", "{task.title}" }
                    }
                }
            }
        }
    }
}

/// One face of the task cell, sliding up as the next task takes its place:
/// the task with its kind, number, status chip and title, or a way to
/// assign one.
#[component]
fn TaskSlot(
    task: Option<MemberTask>,
    presence: PresenceRow,
    motion: PresenceMotion,
    member_id: &'static str,
    name: &'static str,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let assign = move |picked: MemberTask| actions.assign_task.call((member_id, picked));
    let change_status = move |status: StatusId| actions.change_status.call((member_id, status));
    rsx! {
        div {
            class: "flex min-w-0 flex-col gap-1.5",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-pop": presence.pop_id(),
            onmounted: move |event| presence.on_mounted(event),
            if let Some(task) = task {
                div { class: "flex min-w-0 items-center gap-2",
                    IssueTypeGem { issue_type: task.issue_type }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{task.number}" }
                    StatusChipMenu {
                        status: task.status,
                        task_number: task.number,
                        on_change: change_status,
                    }
                }
                p { class: "line-clamp-2 text-[13px] leading-snug", "{task.title}" }
            } else {
                div { class: "flex items-center gap-3",
                    AssignTaskMenu { name, open_tasks, on_assign: assign }
                    span { class: "text-muted-foreground hidden text-xs sm:inline",
                        "No task in progress"
                    }
                }
            }
        }
    }
}

/// The task the member holds, or a way to assign one; the two swap in
/// place.
#[component]
fn TaskCell(member: Member, open_tasks: Vec<MemberTask>, actions: MemberActions) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = task_swap_of(should_reduce_motion());
    let slots = use_swap(&member.task, swap_key_of);
    let slot_rows = slots.rows();
    rsx! {
        for row in slot_rows {
            TaskSlot {
                key: "{row.key}",
                task: row.item,
                presence: row.presence,
                motion: variants,
                member_id: member.id,
                name: member.name,
                open_tasks: open_tasks.clone(),
                actions,
            }
        }
    }
}

/// The actions on a member: unassign their task, change their role, remove
/// them.
#[component]
fn MemberMenu(member: Member, actions: MemberActions) -> Element {
    let member_id = member.id;
    let task_number = task_number_of(&member);
    let has_task = task_number.is_some();
    let unassign_label = unassign_label_of(task_number);
    let role_value = role_value_of(member.role);
    let change_role = move |value: String| {
        let Some(role) = role_of(&value) else {
            return;
        };
        actions.change_role.call((member_id, role));
    };
    let trigger_label = format!("Actions for {}", member.name);
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, "text-muted-foreground"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: trigger_label, class: trigger_class, EllipsisIcon {} }
            DropdownMenuContent { align: Align::End, class: "w-56",
                if has_task {
                    DropdownMenuItem { onclick: move |_| actions.unassign_task.call(member_id),
                        XIcon {}
                        "{unassign_label}"
                    }
                }
                DropdownMenuSub {
                    DropdownMenuSubTrigger {
                        ShieldCheckIcon {}
                        "Change role"
                    }
                    DropdownMenuSubContent {
                        DropdownMenuRadioGroup { value: role_value, on_value_change: change_role,
                            for role in ROLES {
                                DropdownMenuRadioItem {
                                    key: "{role_value_of(role)}",
                                    value: role_value_of(role),
                                    close_on_click: true,
                                    "{role_label_of(role)}"
                                }
                            }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    disabled: member.is_current_user,
                    onclick: move |_| actions.remove_member.call(member_id),
                    TrashIcon {}
                    "Remove from team"
                }
            }
        }
    }
}

/// One task of the day: its time and its share of the total, the bar
/// growing as time is added.
#[component]
fn ActivityRow(entry: ActivityEntry, total: u32) -> Element {
    let share = share_of(entry.minutes, total);
    let bar_style = format!("width:{share}%");
    rsx! {
        li { class: ACTIVITY_ROW,
            span { class: "flex min-w-0 items-center gap-2 text-[13px]",
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{entry.number}"
                }
                span { class: "truncate", "{entry.title}" }
            }
            span { class: "bg-foreground/[0.06] col-span-2 h-1 overflow-hidden rounded-full sm:col-span-1",
                span { style: bar_style, class: ACTIVITY_BAR }
            }
            DurationFigure {
                minutes: entry.minutes,
                class: "row-start-1 justify-end text-[13px] font-medium sm:row-auto",
            }
            span { class: "text-muted-foreground hidden text-right text-xs tabular-nums sm:block",
                "{share}%"
            }
        }
    }
}

/// Today's tasks of the member with their time, and quick buttons that
/// add time to the task they hold.
#[component]
fn ActivityPanel(member: Member, panel_id: String, actions: MemberActions) -> Element {
    let member_id = member.id;
    let total = total_today_of(&member);
    let has_activity = !member.activity.is_empty();
    let task_number = task_number_of(&member);
    let has_task = task_number.is_some();
    let add_time_label = add_time_label_of(task_number);
    rsx! {
        div {
            id: panel_id,
            class: "bg-foreground/[0.04] flex flex-col gap-3 px-4 py-3",
            p { class: "text-muted-foreground text-xs font-medium", "Today" }
            if has_activity {
                ul { class: "flex flex-col gap-2.5",
                    for entry in member.activity {
                        ActivityRow { key: "{entry.task_id}", entry, total }
                    }
                }
            } else {
                p { class: "text-muted-foreground text-[13px]", "No time tracked today" }
            }
            if has_task {
                div { class: "flex flex-wrap items-center gap-2",
                    span { class: "text-muted-foreground text-xs", "{add_time_label}" }
                    for minutes in QUICK_TIME {
                        Button {
                            key: "{minutes}",
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            onclick: move |_| actions.add_time.call((member_id, minutes)),
                            class: "tabular-nums",
                            "{quick_time_label_of(minutes)}"
                        }
                    }
                }
            }
        }
    }
}

/// A phone shows the task under the name, as the task column is hidden.
#[component]
fn PhoneTaskLine(task: Option<MemberTask>) -> Element {
    let Some(task) = task else {
        return rsx! {
            p { class: "text-muted-foreground truncate text-xs md:hidden", "No task in progress" }
        };
    };
    rsx! {
        p { class: "flex min-w-0 items-center gap-1.5 text-xs md:hidden",
            IssueTypeGem { issue_type: task.issue_type, class: "size-3.5" }
            span { class: "text-muted-foreground shrink-0 tabular-nums", "{task.number}" }
            span { class: "truncate", "{task.title}" }
        }
    }
}

/// The day's total, pressed to fold today's activity open.
#[component]
fn TotalPill(
    name: &'static str,
    total: u32,
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
) -> Element {
    let duration = format_duration(total);
    let activity_label = format!("Today’s activity of {name}: {duration}");
    let controls = controls_of(is_open, &panel_id);
    let chevron_class = chevron_class_of(is_open);
    rsx! {
        button {
            r#type: "button",
            aria_label: activity_label,
            aria_expanded: "{is_open}",
            aria_controls: controls,
            onclick: move |_| on_toggle.call(()),
            class: TOTAL_BUTTON,
            ChartLineIcon { class: "text-muted-foreground hidden size-3.5 sm:block" }
            DurationFigure { minutes: total }
            ChevronDownIcon { class: chevron_class }
        }
    }
}

/// One member as a row of the table surface, on the columns of the card
/// view.
#[component]
pub fn MemberRow(
    member: Member,
    presence: PresenceRow,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
) -> Element {
    let mut is_activity_open = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let row_presence = use_row_presence(presence, row_motion);
    let panel_motion = panel_presence_of(should_reduce_motion());
    let is_open = is_activity_open();
    let panel = use_presence(is_open, panel_motion);
    let panel_id = use_id();
    let member_id = member.id;
    let worked = worked_today_of(&member);
    let total = total_today_of(&member);
    let row_class = row_class_of(member.is_current_user);
    let manager_note = manager_note_of(member.role);
    let task_number = task_number_of(&member);
    let change_estimate = move |minutes: u32| actions.change_estimate.call((member_id, minutes));
    let name_cell_class = cn(&[CELL, TABLE_ROW_HEIGHT, "gap-3"]);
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
    rsx! {
        div {
            role: "row",
            class: row_class,
            style: row_presence.style(),
            "data-ndekoui-presence": row_presence.mark(),
            onmounted: move |event| row_presence.on_mounted(event),
            div { role: "cell", class: name_cell_class,
                PresenceAvatar { name: member.name, presence: member.presence }
                div { class: "flex min-w-0 flex-col gap-0.5",
                    p { class: "flex min-w-0 items-center gap-2 text-[13px] font-medium",
                        span { class: "truncate", "{member.name}" }
                        if member.is_current_user {
                            Badge {
                                variant: BadgeVariant::Secondary,
                                class: "text-muted-foreground",
                                "You"
                            }
                        }
                    }
                    p { class: "text-muted-foreground hidden truncate text-xs md:block",
                        "{member.title}"
                        "{manager_note}"
                    }
                    PhoneTaskLine { task: member.task }
                }
            }
            div { role: "cell", class: task_cell_class,
                TaskCell { member: member.clone(), open_tasks, actions }
            }
            div { role: "cell", class: worked_cell_class,
                DurationFigure { minutes: worked, class: "text-[13px] font-medium" }
            }
            div { role: "cell", class: estimate_cell_class,
                if let Some(task_number) = task_number {
                    EstimateField {
                        minutes: member.estimate_minutes,
                        task_number,
                        on_change: change_estimate,
                    }
                } else {
                    span { class: "text-muted-foreground text-[13px]",
                        span { aria_hidden: "true", "–" }
                        span { class: "sr-only", "No task" }
                    }
                }
            }
            div { role: "cell", class: total_cell_class,
                TotalPill {
                    name: member.name,
                    total,
                    is_open,
                    panel_id: panel_id.clone(),
                    on_toggle: move |()| is_activity_open.toggle(),
                }
            }
            div { role: "cell", class: menu_cell_class,
                MemberMenu { member: member.clone(), actions }
            }
            if panel.is_mounted() {
                div {
                    class: "col-span-full overflow-hidden",
                    style: panel.style(),
                    "data-ndekoui-presence": panel.mark(),
                    onmounted: move |event| panel.on_mounted(event),
                    ActivityPanel { member, panel_id, actions }
                }
            }
        }
    }
}
