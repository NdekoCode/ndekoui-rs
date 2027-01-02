use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::board_model::BoardCard;
use super::data::PriorityId;
use super::task_glyphs::IssueTypeGem;
use super::task_model::{labels_of, people_of, priority_of};

const VISIBLE_LABELS: usize = 2;

const VISIBLE_ASSIGNEES: usize = 3;

pub fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn tracked_card_look() -> Look {
    Look::new().ring_color(theme().primary.opacity(0.45))
}

fn worked_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

pub fn format_duration(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

fn progress_of(task: &BoardCard) -> u32 {
    if task.estimate_minutes == 0 {
        return 0;
    }
    let ratio = f64::from(task.worked_minutes) / f64::from(task.estimate_minutes);
    let scaled = ratio * 100.0;
    let rounded = scaled.round();
    let progress = rounded.min(100.0);
    progress as u32
}

fn worked_tint_of(is_tracked: bool) -> Look {
    if is_tracked {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new()
}

struct AssigneeStack {
    key: Key,
    assignee_ids: Vec<&'static str>,
}

component!(AssigneeStack);

impl AssigneeStack {
    #[track_caller]
    pub fn new(assignee_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            assignee_ids,
        }
    }
}

impl RenderOnce for AssigneeStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { assignee_ids, .. } = self;

        let people = people_of(&assignee_ids);
        let shown_count = people.len().min(VISIBLE_ASSIGNEES);
        let hidden_count = people.len() - shown_count;
        let has_hidden = hidden_count > 0;
        let is_unassigned = people.is_empty();
        if is_unassigned {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Unassigned")
                .into_any_element();
        }
        let names: Vec<&str> = people.iter().map(|person| person.name).collect();
        let assigned_text = format!("Assigned to {}", names.join(", "));
        let shown = &people[..shown_count];
        div()
            .look(Look::new().flex().items_center())
            .children(shown.iter().map(|person| {
                Avatar::new()
                    .key(person.id)
                    .look(
                        Look::new()
                            .ring(px(2.0), theme().card)
                            .ml_neg_1()
                            .size_5()
                            .first(|look| look.ml_0()),
                    )
                    .seed(person.name)
            }))
            .when(has_hidden, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().muted)
                                .text_color(theme().muted_foreground)
                                .ring(px(2.0), theme().card)
                                .ml_neg_1()
                                .flex()
                                .size_5()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .text_size(px(9.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(format!("+{hidden_count}")),
                )
            })
            .child(div().look(Look::new().sr_only()).child(assigned_text))
            .into_any_element()
    }
}

pub struct TaskCardBody {
    key: Key,
    task: BoardCard,
}

component!(TaskCardBody);

#[allow(dead_code)]
impl TaskCardBody {
    #[track_caller]
    pub fn new(task: BoardCard) -> Self {
        Self {
            key: Key::here(),
            task,
        }
    }
}

impl RenderOnce for TaskCardBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let priority = priority_of(task.priority);
        let has_priority = task.priority != PriorityId::None;
        let labels = labels_of(&task.label_ids);
        let shown_count = labels.len().min(VISIBLE_LABELS);
        let hidden_label_count = labels.len() - shown_count;
        let has_hidden_labels = hidden_label_count > 0;
        let has_estimate = task.estimate_minutes > 0;
        let progress = progress_of(&task);
        let progress_style = Look::new().w(relative(progress as f32 / 100.0));
        let worked = format_duration(task.worked_minutes);
        let estimate = format_duration(task.estimate_minutes);
        let meter_label = format!("{worked} of {estimate} estimated");
        let own_worked_look = cn([worked_look(), worked_tint_of(task.is_tracked)]);
        let size_text = task.size.map(|size| format!("Size {}", size.label()));
        let shown_labels = &labels[..shown_count];
        div()
            .look(Look::new().flex().flex_col().gap_2p5().p_3())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1())
                    .when(has_priority, |parent| {
                        parent.child(
                            Chip::new()
                                .color(css_color(priority.color))
                                .child(priority.name),
                        )
                    })
                    .when_some(size_text, |parent, size_text| {
                        parent.child(
                            Badge::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .variant(BadgeVariant::Secondary)
                                .child(size_text),
                        )
                    })
                    .children(shown_labels.iter().map(|label| {
                        Chip::new()
                            .key(label.id)
                            .color(css_color(label.color))
                            .child(label.name)
                    }))
                    .when(has_hidden_labels, |parent| {
                        parent.child(
                            Badge::new()
                                .look(Look::new().text_color(theme().muted_foreground).tabular())
                                .variant(BadgeVariant::Secondary)
                                .child(format!("+{hidden_label_count}")),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(IssueTypeGem::new(task.kind))
                            .child(task.number.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .line_clamp(2)
                                    .text_size(px(13.0))
                                    .line_height(relative(1.375))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(task.title.clone()),
                    ),
            )
            .when(has_estimate, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .h_1()
                                .overflow_hidden()
                                .rounded_full(),
                        )
                        .role(Role::Meter)
                        .aria_label(meter_label)
                        .aria_min_numeric_value(0f64)
                        .aria_max_numeric_value(100f64)
                        .aria_numeric_value((progress) as f64)
                        .child(
                            div().look(cn([
                                progress_style,
                                Look::new()
                                    .bg(theme().primary)
                                    .block()
                                    .h_full()
                                    .rounded_full(),
                            ])),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .border_dashed()
                            .pt_2p5(),
                    )
                    .child(AssigneeStack::new(task.assignee_ids.clone()))
                    .child(
                        div()
                            .look(own_worked_look)
                            .when(task.is_tracked, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().primary)
                                                .size_1p5()
                                                .rounded_full(),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().sr_only())
                                                .child("Timer running,"),
                                        ),
                                )
                            })
                            .when(!task.is_tracked, |parent| {
                                parent.child(ClockIcon::new().look(Look::new().size_3p5()))
                            })
                            .child(worked),
                    ),
            )
    }
}
