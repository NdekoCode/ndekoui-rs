use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ChartLineIcon, ChevronDownIcon, EllipsisIcon, PlusIcon, ShieldCheckIcon, TrashIcon, XIcon,
};
use ndekoui_gpui::motion::{
    Length, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};

use super::data::{
    ActivityEntry, Member, MemberTask, RoleName, StatusId, role_label_of, role_of, role_value_of,
};
use super::estimate_field::EstimateField;
use super::member_parts::{
    DurationFigure, IssueTypeGem, PresenceAvatar, StatusChipMenu, format_duration, row_presence_of,
    table_grid_look, table_row_height_look, total_today_of, worked_today_of,
};

#[derive(Clone, PartialEq)]
pub struct MemberActions {
    pub assign_task: Callback<(&'static str, MemberTask)>,
    pub unassign_task: Callback<&'static str>,
    pub change_status: Callback<(&'static str, StatusId)>,
    pub change_estimate: Callback<(&'static str, u32)>,
    pub add_time: Callback<(&'static str, u32)>,
    pub change_role: Callback<(&'static str, RoleName)>,
    pub remove_member: Callback<&'static str>,
}

fn own_row_look() -> Look {
    Look::new().bg(theme().primary.opacity(0.04))
}

fn cell_look() -> Look {
    Look::new().flex().min_w_0().items_center().px_4().py_3()
}

fn figure_cell_look() -> Look {
    Look::new()
        .hairline_l()
        .border_color(theme().border)
        .hidden()
        .justify_center()
        .xl(|look| look.flex())
}

fn assign_trigger_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .border_dashed()
        .px_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.border_color(theme().foreground.opacity(0.35))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.border_color(theme().foreground.opacity(0.35))
        })
}

fn total_button_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .flex()
        .h_7()
        .w_fit()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .when_data("aria-expanded", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn activity_row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_4()
        .gap_y_1p5()
        .sm(|look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(8.0),
                Track::Rem(4.5),
                Track::Rem(2.5),
            ])
        })
}

fn activity_bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .rounded_full()
        .transition(Moves::SIZE, 300, Curve::OutStrong)
}

const QUICK_TIME: [u32; 3] = [15, 30, 60];

const ROLES: [RoleName; 3] = [RoleName::Manager, RoleName::Member, RoleName::Viewer];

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

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

fn row_look_of(is_current_user: bool) -> Look {
    if is_current_user {
        return cn([
            table_grid_look(),
            Look::new().bg(theme().card),
            own_row_look(),
        ]);
    }
    cn([table_grid_look(), Look::new().bg(theme().card)])
}

fn manager_note_of(role: RoleName) -> &'static str {
    if role == RoleName::Manager {
        return " · Manager";
    }
    ""
}

struct AssignTaskMenu {
    key: Key,
    name: &'static str,
    open_tasks: Vec<MemberTask>,
    on_assign: EventHandler<MemberTask>,
}

component!(AssignTaskMenu);

impl AssignTaskMenu {
    #[track_caller]
    pub fn new(open_tasks: Vec<MemberTask>) -> Self {
        Self {
            key: Key::here(),
            name: "",
            open_tasks,
            on_assign: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn on_assign(mut self, on_assign: impl Fn(MemberTask) + 'static) -> Self {
        self.on_assign = Callback::new(on_assign);
        self
    }
}

impl RenderOnce for AssignTaskMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            open_tasks,
            on_assign,
            ..
        } = self;

        let trigger_label = format!("Assign a task to {name}");
        let has_no_open_task = open_tasks.is_empty();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(assign_trigger_look())
                    .aria_label(trigger_label)
                    .child(PlusIcon::new().look(Look::new().size_3p5()))
                    .child("Assign task"),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_80())
                    .child(DropdownMenuLabel::new().child("Open tasks"))
                    .when(has_no_open_task, |parent| {
                        parent.child(
                            DropdownMenuItem::new()
                                .disabled(true)
                                .child("No open task left to assign"),
                        )
                    })
                    .children(open_tasks.into_iter().map(|task| {
                        DropdownMenuItem::new()
                            .key(task.id)
                            .on_click({
                                let on_assign = on_assign.clone();
                                let task = task.clone();
                                move |_| on_assign.call(task)
                            })
                            .child(IssueTypeGem::new(task.issue_type))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(task.number),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(task.title),
                            )
                    })),
            )
    }
}

struct TaskSlot {
    key: Key,
    task: Option<MemberTask>,
    presence: PresenceRow,
    motion: PresenceMotion,
    member_id: &'static str,
    name: &'static str,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
}

component!(TaskSlot);

impl TaskSlot {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        open_tasks: Vec<MemberTask>,
        actions: MemberActions,
    ) -> Self {
        Self {
            key: Key::here(),
            task: None,
            presence,
            motion,
            member_id: "",
            name: "",
            open_tasks,
            actions,
        }
    }

    pub fn task(mut self, task: MemberTask) -> Self {
        self.task = Some(task);
        self
    }

    pub fn member_id(mut self, member_id: &'static str) -> Self {
        self.member_id = member_id;
        self
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for TaskSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            presence,
            motion,
            member_id,
            name,
            open_tasks,
            actions,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let assign = {
            let actions = actions.clone();
            let member_id = member_id;
            move |picked: MemberTask| actions.assign_task.call((member_id, picked))
        };
        let change_status = move |status: StatusId| actions.change_status.call((member_id, status));
        div()
            .look(cn([
                Look::new().flex().min_w_0().flex_col().gap_1p5(),
                presence.look(),
            ]))
            .map(|parent| {
                if let Some(task) = task {
                    return parent
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().items_center().gap_2())
                                .child(IssueTypeGem::new(task.issue_type))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(task.number),
                                )
                                .child(
                                    StatusChipMenu::new(task.status)
                                        .task_number(task.number)
                                        .on_change(change_status),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .line_clamp(2)
                                        .text_size(px(13.0))
                                        .line_height(relative(1.375)),
                                )
                                .child(task.title),
                        );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_3())
                        .child(AssignTaskMenu::new(open_tasks).name(name).on_assign(assign))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .hidden()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .sm(|look| look.block()),
                                )
                                .child("No task in progress"),
                        ),
                )
            })
            .carried(presence)
    }
}

struct TaskCell {
    key: Key,
    member: Member,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
}

roots!(TaskCell);

impl TaskCell {
    #[track_caller]
    pub fn new(member: Member, open_tasks: Vec<MemberTask>, actions: MemberActions) -> Self {
        Self {
            key: Key::here(),
            member,
            open_tasks,
            actions,
        }
    }
}

impl RenderRoots for TaskCell {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            member,
            open_tasks,
            actions,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = task_swap_of(should_reduce_motion());
        let slots = use_swap(window, cx, &member.task, swap_key_of);
        let slot_rows = slots.rows();
        Roots::new().children(slot_rows.into_iter().map(|row| {
            TaskSlot::new(row.presence, variants, open_tasks.clone(), actions.clone())
                .key(row.key)
                .when_some(row.item, |parent, task| parent.task(task))
                .member_id(member.id)
                .name(member.name)
        }))
    }
}

struct MemberMenu {
    key: Key,
    member: Member,
    actions: MemberActions,
}

component!(MemberMenu);

impl MemberMenu {
    #[track_caller]
    pub fn new(member: Member, actions: MemberActions) -> Self {
        Self {
            key: Key::here(),
            member,
            actions,
        }
    }
}

impl RenderOnce for MemberMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member, actions, ..
        } = self;

        let member_id = member.id;
        let task_number = task_number_of(&member);
        let has_task = task_number.is_some();
        let unassign_label = unassign_label_of(task_number);
        let role_value = role_value_of(member.role);
        let change_role = {
            let actions = actions.clone();
            let member_id = member_id;
            move |value: String| {
                let Some(role) = role_of(&value) else {
                    return;
                };
                actions.change_role.call((member_id, role));
            }
        };
        let trigger_label = format!("Actions for {}", member.name);
        let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([
            trigger_look,
            Look::new().text_color(theme().muted_foreground),
        ]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .align(Align::End)
                    .when(has_task, |parent| {
                        parent.child(
                            DropdownMenuItem::new()
                                .on_click({
                                    let actions = actions.clone();
                                    let member_id = member_id;
                                    move |_| actions.unassign_task.call(member_id)
                                })
                                .child(XIcon::new())
                                .child(unassign_label),
                        )
                    })
                    .child(
                        DropdownMenuSub::new()
                            .child(
                                DropdownMenuSubTrigger::new()
                                    .child(ShieldCheckIcon::new())
                                    .child("Change role"),
                            )
                            .child(
                                DropdownMenuSubContent::new().child(
                                    DropdownMenuRadioGroup::new()
                                        .value(role_value)
                                        .on_value_change(change_role)
                                        .children(ROLES.into_iter().map(|role| {
                                            DropdownMenuRadioItem::new()
                                                .key(role_value_of(role))
                                                .value(role_value_of(role))
                                                .close_on_click(true)
                                                .child(role_label_of(role))
                                        })),
                                ),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .disabled(member.is_current_user)
                            .on_click(move |_| actions.remove_member.call(member_id))
                            .child(TrashIcon::new())
                            .child("Remove from team"),
                    ),
            )
    }
}

struct ActivityRow {
    key: Key,
    entry: ActivityEntry,
    total: u32,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(entry: ActivityEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            total: 0,
        }
    }

    pub fn total(mut self, total: u32) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, total, .. } = self;

        let share = share_of(entry.minutes, total);
        let bar_style = Look::new().w(relative(share as f32 / 100.0));
        div()
            .look(activity_row_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(entry.number),
                    )
                    .child(div().look(Look::new().truncate()).child(entry.title)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .col_span(2)
                            .h_1()
                            .overflow_hidden()
                            .rounded_full()
                            .sm(|look| look.col_span(1)),
                    )
                    .child(div().look(cn([bar_style, activity_bar_look()]))),
            )
            .child(
                DurationFigure::new()
                    .look(
                        Look::new()
                            .row_start(1)
                            .justify_end()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .sm(|look| look.row_start_auto()),
                    )
                    .minutes(entry.minutes),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .sm(|look| look.block()),
                    )
                    .child(format!("{share}%")),
            )
    }
}

#[allow(dead_code)]
struct ActivityPanel {
    key: Key,
    member: Member,
    panel_id: String,
    actions: MemberActions,
}

component!(ActivityPanel);

#[allow(dead_code)]
impl ActivityPanel {
    #[track_caller]
    pub fn new(member: Member, actions: MemberActions) -> Self {
        Self {
            key: Key::here(),
            member,
            panel_id: String::new(),
            actions,
        }
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }
}

impl RenderOnce for ActivityPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member, actions, ..
        } = self;

        let member_id = member.id;
        let total = total_today_of(&member);
        let has_activity = !member.activity.is_empty();
        let task_number = task_number_of(&member);
        let has_task = task_number.is_some();
        let add_time_label = add_time_label_of(task_number);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px_4()
                    .py_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Today"),
            )
            .map(|parent| {
                if has_activity {
                    return parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .role(Role::List)
                            .children(member.activity.into_iter().map(|entry| {
                                ActivityRow::new(entry).key(entry.task_id).total(total)
                            })),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("No time tracked today"),
                )
            })
            .when(has_task, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(add_time_label),
                        )
                        .children(QUICK_TIME.into_iter().map(|minutes| {
                            Button::new()
                                .key(minutes.to_string())
                                .look(Look::new().tabular())
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let actions = actions.clone();
                                    let member_id = member_id;
                                    let minutes = minutes.clone();
                                    move |_| actions.add_time.call((member_id, minutes))
                                })
                                .child(quick_time_label_of(minutes))
                        })),
                )
            })
    }
}

struct PhoneTaskLine {
    key: Key,
    task: Option<MemberTask>,
}

component!(PhoneTaskLine);

impl PhoneTaskLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            task: None,
        }
    }

    pub fn task(mut self, task: MemberTask) -> Self {
        self.task = Some(task);
        self
    }
}

impl RenderOnce for PhoneTaskLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let Some(task) = task else {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .truncate()
                        .text_xs()
                        .line_height(rems(1.0))
                        .md(|look| look.hidden()),
                )
                .child("No task in progress")
                .into_any_element();
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .md(|look| look.hidden()),
            )
            .child(IssueTypeGem::new(task.issue_type).look(Look::new().size_3p5()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .tabular(),
                    )
                    .child(task.number),
            )
            .child(div().look(Look::new().truncate()).child(task.title))
            .into_any_element()
    }
}

#[allow(dead_code)]
struct TotalPill {
    key: Key,
    name: &'static str,
    total: u32,
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
}

component!(TotalPill);

#[allow(dead_code)]
impl TotalPill {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            total: 0,
            is_open: false,
            panel_id: String::new(),
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn total(mut self, total: u32) -> Self {
        self.total = total;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TotalPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            total,
            is_open,
            on_toggle,
            ..
        } = self;

        let duration = format_duration(total);
        let activity_label = format!("Today’s activity of {name}: {duration}");
        let own_chevron_look = chevron_look_of(is_open);
        html::button()
            .look(total_button_look())
            .aria_label(activity_label)
            .aria_expanded(is_open)
            .on_click(move |_| on_toggle.call(()))
            .child(
                ChartLineIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .hidden()
                        .size_3p5()
                        .sm(|look| look.block()),
                ),
            )
            .child(DurationFigure::new().minutes(total))
            .child(ChevronDownIcon::new().look(own_chevron_look))
    }
}

pub struct MemberRow {
    key: Key,
    member: Member,
    presence: PresenceRow,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
}

component!(MemberRow);

#[allow(dead_code)]
impl MemberRow {
    #[track_caller]
    pub fn new(
        member: Member,
        presence: PresenceRow,
        open_tasks: Vec<MemberTask>,
        actions: MemberActions,
    ) -> Self {
        Self {
            key: Key::here(),
            member,
            presence,
            open_tasks,
            actions,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            presence,
            open_tasks,
            actions,
            ..
        } = self;

        let is_activity_open = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let row_presence = use_row_presence(window, cx, presence, row_motion);
        let panel_motion = panel_presence_of(should_reduce_motion());
        let is_open = is_activity_open();
        let panel = use_presence(window, cx, is_open, panel_motion);
        let panel_id = use_id(window, cx);
        let member_id = member.id;
        let worked = worked_today_of(&member);
        let total = total_today_of(&member);
        let row_look = row_look_of(member.is_current_user);
        let manager_note = manager_note_of(member.role);
        let task_number = task_number_of(&member);
        let change_estimate = {
            let actions = actions.clone();
            move |minutes: u32| actions.change_estimate.call((member_id, minutes))
        };
        let name_cell_look = cn([cell_look(), table_row_height_look(), Look::new().gap_3()]);
        let task_cell_look = cn([
            cell_look(),
            Look::new()
                .hairline_l()
                .border_color(theme().border)
                .hidden()
                .md(|look| look.flex()),
        ]);
        let worked_cell_look = cn([cell_look(), figure_cell_look()]);
        let estimate_cell_look = cn([cell_look(), figure_cell_look()]);
        let total_cell_look = cn([
            cell_look(),
            Look::new()
                .border_color(theme().border)
                .justify_end()
                .px_2()
                .md(|look| look.hairline_l().justify_center().px_4()),
        ]);
        let menu_cell_look = cn([
            cell_look(),
            Look::new()
                .border_color(theme().border)
                .justify_center()
                .px_0()
                .md(|look| look.hairline_l().px_0()),
        ]);
        div()
            .look(cn([row_look, row_presence.look()]))
            .role(Role::Row)
            .child(
                div()
                    .look(name_cell_look)
                    .role(Role::Cell)
                    .child(PresenceAvatar::new(member.presence).name(member.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(div().look(Look::new().truncate()).child(member.name))
                                    .when(member.is_current_user, |parent| {
                                        parent.child(
                                            Badge::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .variant(BadgeVariant::Secondary)
                                                .child("You"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hidden()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .md(|look| look.block()),
                                    )
                                    .child(format!("{}{manager_note}", member.title)),
                            )
                            .child(
                                PhoneTaskLine::new()
                                    .when_some(member.task, |parent, task| parent.task(task)),
                            ),
                    ),
            )
            .child(div().look(task_cell_look).role(Role::Cell).children(
                TaskCell::new(member.clone(), open_tasks, actions.clone()).roots(window, cx),
            ))
            .child(
                div().look(worked_cell_look).role(Role::Cell).child(
                    DurationFigure::new()
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .minutes(worked),
                ),
            )
            .child(
                div()
                    .look(estimate_cell_look)
                    .role(Role::Cell)
                    .map(|parent| {
                        if let Some(task_number) = task_number {
                            return parent.child(
                                EstimateField::new()
                                    .minutes(member.estimate_minutes)
                                    .task_number(task_number)
                                    .on_change(change_estimate),
                            );
                        }
                        parent.child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(div().look(Look::new()).data("aria-hidden", true).child("–"))
                                .child(div().look(Look::new().sr_only()).child("No task")),
                        )
                    }),
            )
            .child(
                div().look(total_cell_look).role(Role::Cell).child(
                    TotalPill::new()
                        .name(member.name)
                        .total(total)
                        .is_open(is_open)
                        .panel_id(panel_id.clone())
                        .on_toggle(move |()| is_activity_open.toggle()),
                ),
            )
            .child(
                div()
                    .look(menu_cell_look)
                    .role(Role::Cell)
                    .child(MemberMenu::new(member.clone(), actions.clone())),
            )
            .when(panel.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().col_span_full().overflow_hidden(),
                            panel.look(),
                        ]))
                        .child(ActivityPanel::new(member, actions).panel_id(panel_id))
                        .carried(panel),
                )
            })
            .carried(row_presence)
    }
}
