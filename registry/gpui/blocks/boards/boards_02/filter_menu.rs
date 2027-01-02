use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{FilterIcon, GaugeIcon, HashIcon, UserIcon, XIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::board_filters::{Filters, active_filter_count_of, toggled_value};
use super::data::{LABELS, LabelId, PEOPLE, PRIORITIES, Priority, Task};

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
        .tabular()
}

const PRIORITY_ORDER: [Priority; 4] = [
    Priority::Urgent,
    Priority::High,
    Priority::Medium,
    Priority::Low,
];

const LABEL_ORDER: [LabelId; 5] = [
    LabelId::Design,
    LabelId::Web,
    LabelId::Mobile,
    LabelId::Api,
    LabelId::Research,
];

#[derive(Clone, Copy, PartialEq)]
enum FilterKey {
    Priority,
    Assignee,
    Label,
}

#[derive(Clone, Copy, PartialEq)]
enum FilterValue {
    Priority(Priority),
    Assignee(&'static str),
    Label(LabelId),
}

#[derive(Clone, Copy, PartialEq)]
enum OptionGlyph {
    Dot(&'static str),
    Person(&'static str),
}

#[derive(Clone, Copy, PartialEq)]
struct FilterOption {
    value: FilterValue,
    label: &'static str,
    count: usize,
    glyph: OptionGlyph,
}

#[derive(Clone, PartialEq)]
struct FilterProperty {
    key: FilterKey,
    label: &'static str,
    options: Vec<FilterOption>,
}

fn priority_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for priority in PRIORITY_ORDER {
        let meta = &PRIORITIES[priority as usize];
        let matching = tasks.iter().filter(|task| task.priority == priority);
        let option = FilterOption {
            value: FilterValue::Priority(priority),
            label: meta.label,
            count: matching.count(),
            glyph: OptionGlyph::Dot(meta.color),
        };
        options.push(option);
    }
    options
}

fn assignee_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for person in PEOPLE {
        let matching = tasks
            .iter()
            .filter(|task| task.assignee_ids.contains(&person.id));
        let option = FilterOption {
            value: FilterValue::Assignee(person.id),
            label: person.name,
            count: matching.count(),
            glyph: OptionGlyph::Person(person.name),
        };
        options.push(option);
    }
    options
}

fn label_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for label in LABEL_ORDER {
        let meta = &LABELS[label as usize];
        let matching = tasks.iter().filter(|task| task.labels.contains(&label));
        let option = FilterOption {
            value: FilterValue::Label(label),
            label: meta.label,
            count: matching.count(),
            glyph: OptionGlyph::Dot(meta.color),
        };
        options.push(option);
    }
    options
}

fn filter_properties_of(tasks: &[Task]) -> Vec<FilterProperty> {
    vec![
        FilterProperty {
            key: FilterKey::Priority,
            label: "Priority",
            options: priority_options_of(tasks),
        },
        FilterProperty {
            key: FilterKey::Assignee,
            label: "Assignee",
            options: assignee_options_of(tasks),
        },
        FilterProperty {
            key: FilterKey::Label,
            label: "Label",
            options: label_options_of(tasks),
        },
    ]
}

fn picked_count_of(filters: &Filters, key: FilterKey) -> usize {
    match key {
        FilterKey::Priority => filters.priorities.len(),
        FilterKey::Assignee => filters.assignee_ids.len(),
        FilterKey::Label => filters.labels.len(),
    }
}

fn is_picked(filters: &Filters, value: FilterValue) -> bool {
    match value {
        FilterValue::Priority(priority) => filters.priorities.contains(&priority),
        FilterValue::Assignee(person_id) => filters.assignee_ids.contains(&person_id),
        FilterValue::Label(label) => filters.labels.contains(&label),
    }
}

fn toggled_filters(filters: &Filters, value: FilterValue) -> Filters {
    let mut next = filters.clone();
    match value {
        FilterValue::Priority(priority) => {
            next.priorities = toggled_value(&filters.priorities, priority);
        }
        FilterValue::Assignee(person_id) => {
            next.assignee_ids = toggled_value(&filters.assignee_ids, person_id);
        }
        FilterValue::Label(label) => {
            next.labels = toggled_value(&filters.labels, label);
        }
    }
    next
}

fn property_glyph_of(key: FilterKey) -> AnyElement {
    match key {
        FilterKey::Priority => GaugeIcon::new().into_any_element(),
        FilterKey::Assignee => UserIcon::new().into_any_element(),
        FilterKey::Label => HashIcon::new().into_any_element(),
    }
}

struct Dot {
    key: Key,
    color: &'static str,
}

component!(Dot);

impl Dot {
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

impl RenderOnce for Dot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, .. } = self;

        let dot_style = Look::new().bg(css_color(color));
        div()
            .look(Look::new().flex().size_4().items_center().justify_center())
            .data("aria-hidden", true)
            .child(div().look(cn([dot_style, Look::new().size_2().rounded_full()])))
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> AnyElement {
    match glyph {
        OptionGlyph::Dot(color) => Dot::new().color(color).into_any_element(),
        OptionGlyph::Person(name) => Avatar::new()
            .look(Look::new().size_4())
            .seed(name)
            .into_any_element(),
    }
}

struct OptionItem {
    key: Key,
    option: FilterOption,
    filters: Filters,
    on_change: EventHandler<Filters>,
}

component!(OptionItem);

impl OptionItem {
    #[track_caller]
    pub fn new(option: FilterOption, filters: Filters) -> Self {
        Self {
            key: Key::here(),
            option,
            filters,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Filters) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for OptionItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            option,
            filters,
            on_change,
            ..
        } = self;

        let is_checked = is_picked(&filters, option.value);
        let toggled = toggled_filters(&filters, option.value);
        DropdownMenuCheckboxItem::new()
            .checked(is_checked)
            .on_checked_change(move |_: bool| on_change.call(toggled.clone()))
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
    }
}

struct PropertyMenu {
    key: Key,
    property: FilterProperty,
    filters: Filters,
    on_change: EventHandler<Filters>,
}

component!(PropertyMenu);

impl PropertyMenu {
    #[track_caller]
    pub fn new(property: FilterProperty, filters: Filters) -> Self {
        Self {
            key: Key::here(),
            property,
            filters,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Filters) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PropertyMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            property,
            filters,
            on_change,
            ..
        } = self;

        let picked_count = picked_count_of(&filters, property.key);
        let has_picked = picked_count > 0;
        DropdownMenuSub::new()
            .child(
                DropdownMenuSubTrigger::new()
                    .child(property_glyph_of(property.key))
                    .child(div().look(Look::new().flex_1()).child(property.label))
                    .when(has_picked, |parent| {
                        parent.child(
                            Kbd::new()
                                .look(Look::new().mr_1())
                                .child(picked_count.to_string()),
                        )
                    }),
            )
            .child(
                DropdownMenuSubContent::new()
                    .look(Look::new().w_56())
                    .children(property.options.into_iter().map(|option| {
                        OptionItem::new(option, filters.clone())
                            .key(option.label)
                            .on_change({
                                let on_change = on_change.clone();
                                move |event| on_change.call(event)
                            })
                    })),
            )
    }
}

pub struct FilterMenu {
    key: Key,
    tasks: Vec<Task>,
    filters: Filters,
    on_change: EventHandler<Filters>,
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
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Filters) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for FilterMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tasks,
            filters,
            on_change,
            ..
        } = self;

        let properties = filter_properties_of(&tasks);
        let active_count = active_filter_count_of(&filters);
        let has_filters = active_count > 0;
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(FilterIcon::new())
                    .child("Filter")
                    .when(has_filters, |parent| {
                        parent.child(
                            div()
                                .look(active_count_look())
                                .child(active_count.to_string())
                                .child(div().look(Look::new().sr_only()).child(" active")),
                        )
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .align(Align::End)
                    .children(properties.into_iter().map(|property| {
                        PropertyMenu::new(property.clone(), filters.clone())
                            .key(property.label)
                            .on_change({
                                let on_change = on_change.clone();
                                move |event| on_change.call(event)
                            })
                    }))
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .disabled(!has_filters)
                            .on_click(move |_| on_change.call(Filters::default()))
                            .child(XIcon::new())
                            .child("Clear filters"),
                    ),
            )
    }
}
