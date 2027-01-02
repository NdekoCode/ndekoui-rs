use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CheckIcon, CircleDashedIcon, CircleIcon, FileSpreadsheetIcon, FileTextIcon, Icon, LayersIcon,
    LoaderCircleIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::{
    ACTIVITY, ActivityItem, FILES, FileKind, MEMBERS, MILESTONES, Milestone, MilestoneState,
    PROJECT, ProjectFile, TASKS, Task, TaskState,
};

fn section_title_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn list_look() -> Look {
    Look::new().flex().flex_col().p_1()
}

const RECENT_COUNT: usize = 4;

fn milestone_glyph_of(state: MilestoneState) -> AnyElement {
    match state {
        MilestoneState::Done => CheckIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_3p5(),
            )
            .into_any_element(),
        MilestoneState::Current => div()
            .look(Look::new().bg(theme().primary).size_2().rounded_full())
            .into_any_element(),
        MilestoneState::Upcoming => CircleDashedIcon::new()
            .look(Look::new().text_color(theme().muted_foreground).size_3p5())
            .into_any_element(),
    }
}

fn milestone_tray_of(state: MilestoneState) -> Look {
    match state {
        MilestoneState::Done => Look::new().bg(theme().success.opacity(0.1)),
        MilestoneState::Current => Look::new().bg(theme().primary.opacity(0.1)),
        MilestoneState::Upcoming => Look::new().bg(theme().foreground.opacity(0.05)),
    }
}

fn task_label_of(state: TaskState) -> &'static str {
    match state {
        TaskState::Todo => "To do",
        TaskState::Doing => "In progress",
        TaskState::Done => "Done",
    }
}

fn task_color_of(state: TaskState) -> &'static str {
    match state {
        TaskState::Todo => "var(--muted-foreground)",
        TaskState::Doing => "var(--info)",
        TaskState::Done => "var(--success)",
    }
}

fn task_glyph_of(state: TaskState) -> Icon {
    match state {
        TaskState::Todo => CircleIcon,
        TaskState::Doing => LoaderCircleIcon,
        TaskState::Done => CheckIcon,
    }
}

fn file_glyph_of(kind: FileKind) -> Icon {
    match kind {
        FileKind::Drawing => LayersIcon,
        FileKind::Sheet => FileSpreadsheetIcon,
        FileKind::Document => FileTextIcon,
    }
}

fn activity_row_of(item: &'static ActivityItem) -> AnyElement {
    div()
        .id(format!("{}-{}", item.person, item.target))
        .look(Look::new().flex().items_start().gap_3().px_3().py_2p5())
        .child(Avatar::new().look(Look::new().size_6()).seed(item.person))
        .child(
            html::inline()
                .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(item.person),
                )
                .child(" ")
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(item.action),
                )
                .child(format!(" {}", item.target)),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex_shrink_0()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(item.when),
        )
        .into_any_element()
}

fn milestone_row_of(milestone: &'static Milestone) -> AnyElement {
    let tray = milestone_tray_of(milestone.state);
    let tray_look = cn([
        Look::new()
            .flex()
            .size_6()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded_full(),
        tray,
    ]);
    div()
        .id(milestone.title)
        .look(
            Look::new()
                .flex()
                .items_center()
                .gap_3()
                .rounded(theme().radius_lg)
                .px_3()
                .py_2p5(),
        )
        .child(
            div()
                .look(tray_look)
                .child(milestone_glyph_of(milestone.state)),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(milestone.title),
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
                .child(milestone.date),
        )
        .into_any_element()
}

fn member_of(name: &'static str) -> AnyElement {
    div()
        .id(name)
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.025))
                .flex()
                .items_center()
                .gap_2p5()
                .rounded(theme().radius_xl)
                .px_3()
                .py_2(),
        )
        .child(Avatar::new().look(Look::new().size_6()).seed(name))
        .child(
            div()
                .look(Look::new().truncate().text_size(px(13.0)))
                .child(name),
        )
        .into_any_element()
}

fn task_row_of(task: &'static Task) -> AnyElement {
    let glyph_of = task_glyph_of(task.state);
    let glyph = glyph_of
        .draw()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0(),
        )
        .into_any_element();
    let color = task_color_of(task.state);
    let label = task_label_of(task.state);
    div()
        .id(task.title)
        .look(
            Look::new()
                .flex()
                .items_center()
                .gap_3()
                .rounded(theme().radius_lg)
                .px_3()
                .py_2p5(),
        )
        .child(glyph)
        .child(
            div()
                .look(
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.0)),
                )
                .child(task.title),
        )
        .child(
            Chip::new()
                .look(Look::new().below_container(px(448.0), |look| look.sr_only()))
                .color(css_color(color))
                .child(label),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .hidden()
                        .w_12()
                        .flex_shrink_0()
                        .text_right()
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular()
                        .at_container(px(384.0), |look| look.block()),
                )
                .child(task.due),
        )
        .child(
            Avatar::new()
                .look(Look::new().size_5())
                .seed(task.owner)
                .role(Role::Image)
                .aria_label(task.owner),
        )
        .into_any_element()
}

fn file_row_of(file: &'static ProjectFile) -> AnyElement {
    let glyph_of = file_glyph_of(file.kind);
    let glyph = glyph_of
        .draw()
        .look(Look::new().text_color(theme().muted_foreground).size_3p5())
        .into_any_element();
    div()
        .id(file.name)
        .look(
            Look::new()
                .flex()
                .items_center()
                .gap_3()
                .rounded(theme().radius_lg)
                .px_3()
                .py_2p5(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .flex()
                        .size_7()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_md),
                )
                .child(glyph),
        )
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(file.name),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(format!("{}, {}", file.updated_by, file.updated)),
                ),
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
                .child(file.size),
        )
        .into_any_element()
}

pub struct OverviewPanel {
    key: Key,
}

component!(OverviewPanel);
ndekoui_gpui::default_new!(OverviewPanel);

#[allow(dead_code)]
impl OverviewPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OverviewPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let own_list_look = cn([surface_look(), list_look()]);
        let recent = &ACTIVITY[..RECENT_COUNT];
        div()
            .look(Look::new().flex().flex_col().gap_8())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(section_title_look()).child("About this project"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(42.0))
                                    .text_sm()
                                    .line_height(relative(1.625)),
                            )
                            .child(PROJECT.summary),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(section_title_look()).child("Milestones"))
                    .child(
                        div().look(own_list_look.clone()).role(Role::List).children(
                            MILESTONES
                                .iter()
                                .map(|milestone| milestone_row_of(milestone)),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(section_title_look()).child("Recent activity"))
                    .child(
                        div()
                            .look(own_list_look)
                            .role(Role::List)
                            .children(recent.iter().map(|item| activity_row_of(item))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(div().look(section_title_look()).child("Team"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_2()
                                    .at_container(px(448.0), |look| look.grid_cols(2))
                                    .at_container(px(768.0), |look| look.grid_cols(3)),
                            )
                            .role(Role::List)
                            .children(MEMBERS.iter().map(|name| member_of(name))),
                    ),
            )
    }
}

pub struct TasksPanel {
    key: Key,
}

component!(TasksPanel);
ndekoui_gpui::default_new!(TasksPanel);

#[allow(dead_code)]
impl TasksPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TasksPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let own_list_look = cn([surface_look(), list_look()]);
        let shown_count = TASKS.len();
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(format!(
                        "Showing {shown_count} of {} tasks, open ones first",
                        PROJECT.tasks_total
                    )),
            )
            .child(
                div()
                    .look(own_list_look)
                    .role(Role::List)
                    .children(TASKS.iter().map(|task| task_row_of(task))),
            )
    }
}

pub struct FilesPanel {
    key: Key,
}

component!(FilesPanel);
ndekoui_gpui::default_new!(FilesPanel);

#[allow(dead_code)]
impl FilesPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FilesPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let own_list_look = cn([surface_look(), list_look()]);
        div()
            .look(own_list_look)
            .role(Role::List)
            .children(FILES.iter().map(|file| file_row_of(file)))
    }
}

pub struct ActivityPanel {
    key: Key,
}

component!(ActivityPanel);
ndekoui_gpui::default_new!(ActivityPanel);

#[allow(dead_code)]
impl ActivityPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ActivityPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let own_list_look = cn([surface_look(), list_look()]);
        div()
            .look(own_list_look)
            .role(Role::List)
            .children(ACTIVITY.iter().map(|item| activity_row_of(item)))
    }
}
