use std::collections::HashMap;

use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    CircleDashedIcon, HashIcon, LayersIcon, ListFilterIcon, UserIcon, UserRoundIcon, XIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{
    ISSUE_TYPES, IssueTypeId, LABELS, PEOPLE, PRIORITIES, Person, PriorityId, STATUSES, StatusId,
    Task,
};
use super::task_glyphs::{IssueTypeGem, PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_model::{
    FilterKey, Filters, NO_ASSIGNEE, active_filter_count_of, assignee_values_of,
};

fn active_count_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .mr_neg_1p5()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

#[derive(Clone, Copy, PartialEq)]
enum OptionGlyph {
    Status(StatusId),
    Priority(PriorityId),
    Person(Person),
    NoAssignee,
    Label(&'static str),
    Kind(IssueTypeId),
}

#[derive(Clone, Copy, PartialEq)]
struct FilterOption {
    value: &'static str,
    label: &'static str,
    glyph: OptionGlyph,
    count: usize,
}

#[derive(Clone, PartialEq)]
struct FilterProperty {
    key: FilterKey,
    label: &'static str,
    options: Vec<FilterOption>,
}

fn count_by(
    tasks: &[Task],
    values_of: impl Fn(&Task) -> Vec<&'static str>,
) -> HashMap<&'static str, usize> {
    let mut counts = HashMap::new();
    for task in tasks {
        for value in values_of(task) {
            let current = counts.entry(value).or_insert(0);
            *current += 1;
        }
    }
    counts
}

fn count_in(counts: &HashMap<&'static str, usize>, value: &str) -> usize {
    let found = counts.get(value);
    found.copied().unwrap_or(0)
}

fn status_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.status.value()]
}

fn priority_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.priority.value()]
}

fn label_values_of(task: &Task) -> Vec<&'static str> {
    task.label_ids.clone()
}

fn kind_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.kind.value()]
}

fn filter_properties_of(tasks: &[Task]) -> Vec<FilterProperty> {
    let status_counts = count_by(tasks, status_values_of);
    let priority_counts = count_by(tasks, priority_values_of);
    let assignee_counts = count_by(tasks, assignee_values_of);
    let label_counts = count_by(tasks, label_values_of);
    let kind_counts = count_by(tasks, kind_values_of);

    let mut assignee_options = Vec::new();
    for person in PEOPLE {
        let option = FilterOption {
            value: person.id,
            label: person.name,
            glyph: OptionGlyph::Person(person),
            count: count_in(&assignee_counts, person.id),
        };
        assignee_options.push(option);
    }
    let nobody = FilterOption {
        value: NO_ASSIGNEE,
        label: "No assignee",
        glyph: OptionGlyph::NoAssignee,
        count: count_in(&assignee_counts, NO_ASSIGNEE),
    };
    assignee_options.push(nobody);

    let mut status_options = Vec::new();
    for status in STATUSES {
        let option = FilterOption {
            value: status.id.value(),
            label: status.name,
            glyph: OptionGlyph::Status(status.id),
            count: count_in(&status_counts, status.id.value()),
        };
        status_options.push(option);
    }

    let mut priority_options = Vec::new();
    for priority in PRIORITIES {
        let option = FilterOption {
            value: priority.id.value(),
            label: priority.name,
            glyph: OptionGlyph::Priority(priority.id),
            count: count_in(&priority_counts, priority.id.value()),
        };
        priority_options.push(option);
    }

    let mut label_options = Vec::new();
    for label in LABELS {
        let option = FilterOption {
            value: label.id,
            label: label.name,
            glyph: OptionGlyph::Label(label.color),
            count: count_in(&label_counts, label.id),
        };
        label_options.push(option);
    }

    let mut kind_options = Vec::new();
    for kind in ISSUE_TYPES {
        let option = FilterOption {
            value: kind.id.value(),
            label: kind.name,
            glyph: OptionGlyph::Kind(kind.id),
            count: count_in(&kind_counts, kind.id.value()),
        };
        kind_options.push(option);
    }

    vec![
        FilterProperty {
            key: FilterKey::Status,
            label: "Status",
            options: status_options,
        },
        FilterProperty {
            key: FilterKey::Priority,
            label: "Priority",
            options: priority_options,
        },
        FilterProperty {
            key: FilterKey::Assignee,
            label: "Assignee",
            options: assignee_options,
        },
        FilterProperty {
            key: FilterKey::Label,
            label: "Label",
            options: label_options,
        },
        FilterProperty {
            key: FilterKey::Kind,
            label: "Type",
            options: kind_options,
        },
    ]
}

fn property_glyph_of(key: FilterKey) -> AnyElement {
    match key {
        FilterKey::Status => CircleDashedIcon::new().into_any_element(),
        FilterKey::Priority => PriorityGlyph::new(PriorityId::High)
            .look(Look::new().text_color(theme().muted_foreground))
            .into_any_element(),
        FilterKey::Assignee => UserIcon::new().into_any_element(),
        FilterKey::Label => HashIcon::new().into_any_element(),
        FilterKey::Kind => LayersIcon::new().into_any_element(),
    }
}

struct LabelDot {
    key: Key,
    color: &'static str,
}

component!(LabelDot);

impl LabelDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            color: "",
        }
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for LabelDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, .. } = self;

        let dot_style = Look::new().bg(css_color(color));
        div()
            .look(cn([
                dot_style,
                Look::new().mx_1().size_2().flex_shrink_0().rounded_full(),
            ]))
            .data("aria-hidden", true)
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> AnyElement {
    match glyph {
        OptionGlyph::Status(status) => StatusGlyph::new(status).into_any_element(),
        OptionGlyph::Priority(priority) => PriorityGlyph::new(priority).into_any_element(),
        OptionGlyph::Person(person) => PersonAvatar::new(person)
            .look(Look::new().size_4().text_size(px(8.0)))
            .into_any_element(),
        OptionGlyph::NoAssignee => UserRoundIcon::new().into_any_element(),
        OptionGlyph::Label(color) => LabelDot::new().color(color).into_any_element(),
        OptionGlyph::Kind(kind) => IssueTypeGem::new(kind).into_any_element(),
    }
}

struct PropertyMenu {
    key: Key,
    property: FilterProperty,
    selected: Vec<&'static str>,
    on_toggle: EventHandler<(FilterKey, &'static str, bool)>,
}

component!(PropertyMenu);

impl PropertyMenu {
    #[track_caller]
    pub fn new(property: FilterProperty, selected: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            property,
            selected,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn((FilterKey, &'static str, bool)) + 'static,
    ) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for PropertyMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            property,
            selected,
            on_toggle,
            ..
        } = self;

        let key = property.key;
        let selected_count = selected.len();
        let has_selection = selected_count > 0;
        DropdownMenuSub::new()
            .child(
                DropdownMenuSubTrigger::new()
                    .child(property_glyph_of(key))
                    .child(div().look(Look::new().flex_1()).child(property.label))
                    .when(has_selection, |parent| {
                        parent.child(Kbd::new().child(selected_count.to_string()))
                    }),
            )
            .child(
                DropdownMenuSubContent::new()
                    .look(Look::new().w_56())
                    .children(property.options.into_iter().map(|option| {
                        DropdownMenuCheckboxItem::new()
                            .key(option.value)
                            .checked(selected.contains(&option.value))
                            .on_checked_change({
                                let key = key.clone();
                                let on_toggle = on_toggle.clone();
                                let option = option.clone();
                                move |checked: bool| {
                                    on_toggle.call((key, option.value, checked));
                                }
                            })
                            .child(option_glyph_of(option.glyph))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(option.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(option.count.to_string()),
                            )
                    })),
            )
    }
}

pub struct FilterMenu {
    key: Key,
    tasks: Vec<Task>,
    filters: Filters,
    on_toggle: EventHandler<(FilterKey, &'static str, bool)>,
    on_clear: EventHandler<()>,
}

component!(FilterMenu);

#[allow(dead_code)]
impl FilterMenu {
    #[track_caller]
    pub fn new(tasks: Vec<Task>, filters: Filters) -> Self {
        Self {
            key: Key::here(),
            tasks,
            filters,
            on_toggle: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn((FilterKey, &'static str, bool)) + 'static,
    ) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for FilterMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tasks,
            filters,
            on_toggle,
            on_clear,
            ..
        } = self;

        let properties = filter_properties_of(&tasks);
        let active_count = active_filter_count_of(&filters);
        let active_value = active_count as f64;
        let has_active = active_count > 0;
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(ListFilterIcon::new())
                    .child("Filter")
                    .when(has_active, |parent| {
                        parent.child(
                            div()
                                .look(active_count_look())
                                .child(MotionNumber::new().value(active_value))
                                .child(div().look(Look::new().sr_only()).child(" active")),
                        )
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .align(Align::End)
                    .children(properties.into_iter().map(|property| {
                        PropertyMenu::new(property.clone(), filters.values(property.key).to_vec())
                            .key(property.label)
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    }))
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .disabled(!has_active)
                            .on_click(move |_| on_clear.call(()))
                            .child(XIcon::new())
                            .child("Clear filters"),
                    ),
            )
    }
}
