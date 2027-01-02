use gpui::{ClickEvent, Empty};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UsersIcon, XIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{LABELS, PEOPLE, PRIORITIES, PriorityId, STATUSES, StatusId, Task};
use super::detail_model::{ESTIMATE_PRESETS, date_presets_of, duration_label, long_date_of};
use super::motion_parts::Swap;
use super::task_edits::TaskPatch;
use super::task_glyphs::{PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_model::{
    is_overdue, labels_of, people_of, priority_id_of, priority_of, status_id_of, status_of,
    toggled_ids,
};

fn value_trigger_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .min_w_0()
        .max_w_full()
        .mx_neg_1p5()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn add_slot_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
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

struct EmptyValue {
    key: Key,
    text: &'static str,
}

component!(EmptyValue);

impl EmptyValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for EmptyValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1(),
            )
            .child(PlusIcon::new().look(Look::new().size_3p5()))
            .child(text)
    }
}

struct PropertyRow {
    key: Key,
    icon: AnyElement,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(PropertyRow);

impl PropertyRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for PropertyRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PropertyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            label,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().min_h_9().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .w(rems(6.75))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0))
                            .svg_look(|look| look.size_4()),
                    )
                    .child(icon)
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_wrap()
                            .items_center()
                            .gap_1(),
                    )
                    .children(children),
            )
    }
}

fn status_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("Status: {name}. Change status")
}

struct StatusValue {
    key: Key,
    status: StatusId,
    on_patch: EventHandler<TaskPatch>,
}

component!(StatusValue);

impl StatusValue {
    #[track_caller]
    pub fn new(status: StatusId) -> Self {
        Self {
            key: Key::here(),
            status,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for StatusValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status, on_patch, ..
        } = self;

        let status_key = status.value();
        let name = status_of(status).name;
        let pick = move |value: String| {
            let picked = status_id_of(&value);
            if let Some(picked) = picked {
                on_patch.call(TaskPatch::Status(picked));
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(value_trigger_look())
                    .aria_label(status_label_of(status))
                    .child(
                        Swap::new()
                            .swap_key(status_key)
                            .content(move || StatusGlyph::new(status)),
                    )
                    .child(div().look(Look::new().truncate()).child(name)),
            )
            .child(
                DropdownMenuContent::new().look(Look::new().w_48()).child(
                    DropdownMenuRadioGroup::new()
                        .value(status_key)
                        .on_value_change(pick)
                        .children(STATUSES.into_iter().map(|option| {
                            DropdownMenuRadioItem::new()
                                .key(option.id.value())
                                .value(option.id.value())
                                .close_on_click(true)
                                .child(StatusGlyph::new(option.id))
                                .child(option.name)
                        })),
                ),
            )
    }
}

fn priority_label_of(priority: PriorityId) -> String {
    let name = priority_of(priority).name;
    format!("Priority: {name}. Change priority")
}

struct PriorityValue {
    key: Key,
    priority: PriorityId,
    on_patch: EventHandler<TaskPatch>,
}

component!(PriorityValue);

impl PriorityValue {
    #[track_caller]
    pub fn new(priority: PriorityId) -> Self {
        Self {
            key: Key::here(),
            priority,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for PriorityValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            priority, on_patch, ..
        } = self;

        let priority_key = priority.value();
        let is_set = priority != PriorityId::None;
        let name = priority_of(priority).name;
        let pick = move |value: String| {
            let picked = priority_id_of(&value);
            if let Some(picked) = picked {
                on_patch.call(TaskPatch::Priority(picked));
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(value_trigger_look())
                    .aria_label(priority_label_of(priority))
                    .map(|parent| {
                        if is_set {
                            return parent
                                .child(
                                    Swap::new()
                                        .swap_key(priority_key)
                                        .content(move || PriorityGlyph::new(priority)),
                                )
                                .child(div().look(Look::new().truncate()).child(name));
                        }
                        parent.child(EmptyValue::new().text("Set priority"))
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(priority_key)
                            .on_value_change(pick)
                            .children(PRIORITIES.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option.id.value())
                                    .value(option.id.value())
                                    .close_on_click(true)
                                    .child(PriorityGlyph::new(option.id))
                                    .child(option.name)
                            })),
                    ),
            )
    }
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

struct PeopleMenu {
    key: Key,
    assignee_ids: Vec<&'static str>,
    on_patch: EventHandler<TaskPatch>,
}

component!(PeopleMenu);

impl PeopleMenu {
    #[track_caller]
    pub fn new(assignee_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            assignee_ids,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for PeopleMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            assignee_ids,
            on_patch,
            ..
        } = self;

        DropdownMenuContent::new()
            .look(Look::new().w(rems(13.0)))
            .children(PEOPLE.into_iter().map(|person| {
                DropdownMenuCheckboxItem::new()
                    .key(person.id)
                    .checked(assignee_ids.contains(&person.id))
                    .on_checked_change({
                        let current_ids = assignee_ids.clone();
                        {
                            let on_patch = on_patch.clone();
                            let person = person.clone();
                            move |checked: bool| {
                                let next = toggled_ids(&current_ids, person.id, checked);
                                on_patch.call(TaskPatch::Assignees(next));
                            }
                        }
                    })
                    .child(PersonAvatar::new(person))
                    .child(person.name)
            }))
    }
}

struct PeopleValue {
    key: Key,
    assignee_ids: Vec<&'static str>,
    on_patch: EventHandler<TaskPatch>,
}

roots!(PeopleValue);

impl PeopleValue {
    #[track_caller]
    pub fn new(assignee_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            assignee_ids,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderRoots for PeopleValue {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            assignee_ids,
            on_patch,
            ..
        } = self;

        let assignees = people_of(&assignee_ids);
        let has_assignees = !assignees.is_empty();
        Roots::new().map(|parent| {
            if has_assignees {
                return parent
                    .children(assignees.into_iter().map(|person| {
                        div()
                            .id(person.id)
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .h_6()
                                    .max_w_40()
                                    .items_center()
                                    .gap_1p5()
                                    .rounded_full()
                                    .pl_0p5()
                                    .pr_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(PersonAvatar::new(person))
                            .child(
                                div()
                                    .look(Look::new().truncate())
                                    .child(first_name_of(person.name)),
                            )
                    }))
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(add_slot_look())
                                    .aria_label("Change people")
                                    .child(PlusIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(
                                PeopleMenu::new(assignee_ids.clone())
                                    .on_patch(move |event| on_patch.call(event)),
                            ),
                    );
            }
            parent.child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(value_trigger_look())
                            .child(EmptyValue::new().text("Add people")),
                    )
                    .child(
                        PeopleMenu::new(assignee_ids.clone())
                            .on_patch(move |event| on_patch.call(event)),
                    ),
            )
        })
    }
}

struct LabelsMenu {
    key: Key,
    label_ids: Vec<&'static str>,
    on_patch: EventHandler<TaskPatch>,
}

component!(LabelsMenu);

impl LabelsMenu {
    #[track_caller]
    pub fn new(label_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label_ids,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for LabelsMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label_ids,
            on_patch,
            ..
        } = self;

        DropdownMenuContent::new()
            .look(Look::new().w_48())
            .children(LABELS.into_iter().map(|label| {
                DropdownMenuCheckboxItem::new()
                    .key(label.id)
                    .checked(label_ids.contains(&label.id))
                    .on_checked_change({
                        let current_ids = label_ids.clone();
                        {
                            let label = label.clone();
                            let on_patch = on_patch.clone();
                            move |checked: bool| {
                                let next = toggled_ids(&current_ids, label.id, checked);
                                on_patch.call(TaskPatch::Labels(next));
                            }
                        }
                    })
                    .child(
                        div()
                            .look(cn([
                                Look::new().bg(css_color(label.color)),
                                Look::new().mx_1().size_2().flex_shrink_0().rounded_full(),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(label.name)
            }))
    }
}

struct LabelsValue {
    key: Key,
    label_ids: Vec<&'static str>,
    on_patch: EventHandler<TaskPatch>,
}

roots!(LabelsValue);

impl LabelsValue {
    #[track_caller]
    pub fn new(label_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label_ids,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderRoots for LabelsValue {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            label_ids,
            on_patch,
            ..
        } = self;

        let labels = labels_of(&label_ids);
        let has_labels = !labels.is_empty();
        Roots::new().map(|parent| {
            if has_labels {
                return parent
                    .children(labels.into_iter().map(|label| {
                        Chip::new()
                            .key(label.id)
                            .look(Look::new().h_6().px_2())
                            .color(css_color(label.color))
                            .child(label.name)
                    }))
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(add_slot_look())
                                    .aria_label("Change labels")
                                    .child(PlusIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(
                                LabelsMenu::new(label_ids.clone())
                                    .on_patch(move |event| on_patch.call(event)),
                            ),
                    );
            }
            parent.child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(value_trigger_look())
                            .child(EmptyValue::new().text("Add label")),
                    )
                    .child(
                        LabelsMenu::new(label_ids.clone())
                            .on_patch(move |event| on_patch.call(event)),
                    ),
            )
        })
    }
}

fn due_tone_of(is_late: bool) -> Look {
    if is_late {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new()
}

struct DueValue {
    key: Key,
    due: Option<String>,
    is_late: bool,
    on_patch: EventHandler<TaskPatch>,
}

component!(DueValue);

impl DueValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            due: None,
            is_late: false,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn due(mut self, due: impl Into<String>) -> Self {
        self.due = Some(due.into());
        self
    }

    pub fn is_late(mut self, is_late: bool) -> Self {
        self.is_late = is_late;
        self
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for DueValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            due,
            is_late,
            on_patch,
            ..
        } = self;

        let has_due = due.is_some();
        let due_key = due.unwrap_or_default();
        let due_label = long_date_of(&due_key);
        let presets = date_presets_of();
        let pick = {
            let on_patch = on_patch.clone();
            move |value: String| on_patch.call(TaskPatch::Due(Some(value)))
        };
        let clear = move |_: ClickEvent| on_patch.call(TaskPatch::Due(None));
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(value_trigger_look())
                    .map(|parent| {
                        if has_due {
                            return parent.child(
                                Swap::new()
                                    .look(due_tone_of(is_late))
                                    .swap_key(due_key.clone())
                                    .content(move || {
                                        Roots::new().child(due_label.clone()).when(
                                            is_late,
                                            |parent| {
                                                parent.child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child(", overdue"),
                                                )
                                            },
                                        )
                                    }),
                            );
                        }
                        parent.child(EmptyValue::new().text("Add date"))
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(due_key.clone())
                            .on_value_change(pick)
                            .children(presets.into_iter().map(|preset| {
                                DropdownMenuRadioItem::new()
                                    .key(preset.label)
                                    .value(preset.date.clone())
                                    .close_on_click(true)
                                    .child(CalendarIcon::new())
                                    .child(div().look(Look::new().flex_1()).child(preset.label))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(long_date_of(&preset.date)),
                                    )
                            })),
                    )
                    .when(has_due, |parent| {
                        parent.child(DropdownMenuSeparator::new()).child(
                            DropdownMenuItem::new()
                                .on_click(clear)
                                .child(XIcon::new())
                                .child("Clear date"),
                        )
                    }),
            )
    }
}

fn estimate_key_of(estimate: Option<u32>) -> String {
    let Some(minutes) = estimate else {
        return String::new();
    };
    minutes.to_string()
}

struct EstimateValue {
    key: Key,
    estimate: Option<u32>,
    on_patch: EventHandler<TaskPatch>,
}

component!(EstimateValue);

impl EstimateValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            estimate: None,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn estimate(mut self, estimate: u32) -> Self {
        self.estimate = Some(estimate);
        self
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for EstimateValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            estimate, on_patch, ..
        } = self;

        let has_estimate = estimate.is_some();
        let estimate_key = estimate_key_of(estimate);
        let minutes = estimate.unwrap_or_default();
        let estimate_label = duration_label(minutes);
        let pick = {
            let on_patch = on_patch.clone();
            move |value: String| {
                let minutes = value.parse::<u32>();
                if let Ok(minutes) = minutes {
                    on_patch.call(TaskPatch::Estimate(Some(minutes)));
                }
            }
        };
        let clear = move |_: ClickEvent| on_patch.call(TaskPatch::Estimate(None));
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(value_trigger_look())
                    .map(|parent| {
                        if has_estimate {
                            return parent.child(
                                Swap::new()
                                    .look(Look::new().tabular())
                                    .swap_key(estimate_key.clone())
                                    .content(move || estimate_label.clone()),
                            );
                        }
                        parent.child(EmptyValue::new().text("Estimate"))
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_40())
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(estimate_key.clone())
                            .on_value_change(pick)
                            .children(ESTIMATE_PRESETS.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option.to_string())
                                    .value(option.to_string())
                                    .close_on_click(true)
                                    .child(ClockIcon::new())
                                    .child(
                                        div()
                                            .look(Look::new().tabular())
                                            .child(duration_label(option)),
                                    )
                            })),
                    )
                    .when(has_estimate, |parent| {
                        parent.child(DropdownMenuSeparator::new()).child(
                            DropdownMenuItem::new()
                                .on_click(clear)
                                .child(XIcon::new())
                                .child("Clear estimate"),
                        )
                    }),
            )
    }
}

pub struct PropertyRows {
    key: Key,
    task: Task,
    on_patch: EventHandler<TaskPatch>,
}

component!(PropertyRows);

#[allow(dead_code)]
impl PropertyRows {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
            on_patch: Callback::new(|_| {}),
        }
    }

    pub fn on_patch(mut self, on_patch: impl Fn(TaskPatch) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }
}

impl RenderOnce for PropertyRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { task, on_patch, .. } = self;

        let is_late = is_overdue(&task);
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_x_8()
                    .at_container(px(576.0), |look| look.grid_cols(2)),
            )
            .child(
                PropertyRow::new()
                    .icon(CircleDashedIcon::new().into_any_element())
                    .label("Status")
                    .child(StatusValue::new(task.status).on_patch({
                        let on_patch = on_patch.clone();
                        move |event| on_patch.call(event)
                    })),
            )
            .child(
                PropertyRow::new()
                    .icon(
                        PriorityGlyph::new(PriorityId::High)
                            .look(Look::new().text_color(theme().muted_foreground))
                            .into_any_element(),
                    )
                    .label("Priority")
                    .child(PriorityValue::new(task.priority).on_patch({
                        let on_patch = on_patch.clone();
                        move |event| on_patch.call(event)
                    })),
            )
            .child(
                PropertyRow::new()
                    .icon(UsersIcon::new().into_any_element())
                    .label("People")
                    .children(
                        PeopleValue::new(task.assignee_ids.clone())
                            .on_patch({
                                let on_patch = on_patch.clone();
                                move |event| on_patch.call(event)
                            })
                            .roots(window, cx),
                    ),
            )
            .child(
                PropertyRow::new()
                    .icon(HashIcon::new().into_any_element())
                    .label("Labels")
                    .children(
                        LabelsValue::new(task.label_ids.clone())
                            .on_patch({
                                let on_patch = on_patch.clone();
                                move |event| on_patch.call(event)
                            })
                            .roots(window, cx),
                    ),
            )
            .child(
                PropertyRow::new()
                    .icon(CalendarIcon::new().into_any_element())
                    .label("Due date")
                    .child(
                        DueValue::new()
                            .when_some(task.due.clone(), |parent, due| parent.due(due))
                            .is_late(is_late)
                            .on_patch({
                                let on_patch = on_patch.clone();
                                move |event| on_patch.call(event)
                            }),
                    ),
            )
            .child(
                PropertyRow::new()
                    .icon(ClockIcon::new().into_any_element())
                    .label("Estimate")
                    .child(
                        EstimateValue::new()
                            .when_some(task.estimate_minutes, |parent, estimate| {
                                parent.estimate(estimate)
                            })
                            .on_patch(move |event| on_patch.call(event)),
                    ),
            )
    }
}
