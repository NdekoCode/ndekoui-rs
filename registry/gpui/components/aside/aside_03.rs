use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::aside_frame::{
    AsideCloseButton, AsideDescription, AsidePreview, AsideTitle, aside_surface_look,
};
use super::parts::motion::{LAYOUT_SLIDE, chip_variants_of};
use super::parts::people::{PEOPLE, Person, first_name_of, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::task_meta::{
    MetaGlyph, PRIORITY_ORDER, PriorityId, STATUS_ORDER, StatusId, priority_id_of,
    priority_meta_of, status_meta_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Due {
    Overdue,
    ThisWeek,
    NextWeek,
    Later,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DuePreset {
    Any,
    Overdue,
    ThisWeek,
    NextWeek,
}

#[derive(Clone)]
struct Task {
    status: StatusId,
    assignee: &'static str,
    priority: PriorityId,
    due: Due,
}

#[derive(Clone, PartialEq)]
struct Filters {
    statuses: Vec<StatusId>,
    assignees: Vec<&'static str>,
    priorities: Vec<PriorityId>,
    due: DuePreset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ActiveFilter {
    Status(StatusId),
    Assignee(&'static str),
    Priority(PriorityId),
    Due,
}

#[derive(Clone)]
struct Preset {
    value: DuePreset,
    key: &'static str,
    label: &'static str,
    chip_label: &'static str,
}

const fn task_of(status: StatusId, assignee: &'static str, priority: PriorityId, due: Due) -> Task {
    Task {
        status,
        assignee,
        priority,
        due,
    }
}

const TASKS: [Task; 24] = [
    task_of(StatusId::Todo, "amara", PriorityId::High, Due::ThisWeek),
    task_of(StatusId::Todo, "priya", PriorityId::Medium, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "priya",
        PriorityId::Urgent,
        Due::Overdue,
    ),
    task_of(
        StatusId::InProgress,
        "lucas",
        PriorityId::High,
        Due::ThisWeek,
    ),
    task_of(
        StatusId::InReview,
        "mateo",
        PriorityId::Medium,
        Due::ThisWeek,
    ),
    task_of(StatusId::Backlog, "hana", PriorityId::Low, Due::Later),
    task_of(StatusId::Done, "amara", PriorityId::Medium, Due::ThisWeek),
    task_of(StatusId::Todo, "mateo", PriorityId::Low, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "amara",
        PriorityId::Medium,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "priya", PriorityId::High, Due::ThisWeek),
    task_of(StatusId::Backlog, "lucas", PriorityId::Low, Due::Later),
    task_of(StatusId::InReview, "priya", PriorityId::High, Due::Overdue),
    task_of(StatusId::Done, "hana", PriorityId::Urgent, Due::ThisWeek),
    task_of(StatusId::Todo, "hana", PriorityId::Medium, Due::Later),
    task_of(
        StatusId::InProgress,
        "mateo",
        PriorityId::Urgent,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "lucas", PriorityId::Medium, Due::NextWeek),
    task_of(StatusId::Backlog, "priya", PriorityId::Low, Due::Later),
    task_of(StatusId::Done, "mateo", PriorityId::High, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "priya",
        PriorityId::Medium,
        Due::NextWeek,
    ),
    task_of(StatusId::Todo, "amara", PriorityId::Low, Due::Later),
    task_of(
        StatusId::InReview,
        "lucas",
        PriorityId::Urgent,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "mateo", PriorityId::High, Due::Overdue),
    task_of(StatusId::Backlog, "amara", PriorityId::Medium, Due::Later),
    task_of(
        StatusId::InProgress,
        "hana",
        PriorityId::High,
        Due::NextWeek,
    ),
];

const DUE_PRESETS: [Preset; 4] = [
    Preset {
        value: DuePreset::Any,
        key: "any",
        label: "Any time",
        chip_label: "Any time",
    },
    Preset {
        value: DuePreset::Overdue,
        key: "overdue",
        label: "Overdue",
        chip_label: "Overdue",
    },
    Preset {
        value: DuePreset::ThisWeek,
        key: "this-week",
        label: "This week",
        chip_label: "Due this week",
    },
    Preset {
        value: DuePreset::NextWeek,
        key: "next-week",
        label: "Next week",
        chip_label: "Due next week",
    },
];

const ASSIGNEE_COUNT: usize = 5;

fn remove_button_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.1)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn footer_look() -> Look {
    Look::new()
        .sticky()
        .bottom_0()
        .mt_auto()
        .flex()
        .items_center()
        .gap_2()
        .px_5()
        .pt_2()
        .pb_4()
}

fn initial_filters() -> Filters {
    Filters {
        statuses: vec![StatusId::Todo, StatusId::InProgress],
        assignees: vec!["priya"],
        priorities: Vec::new(),
        due: DuePreset::Any,
    }
}

fn no_filters() -> Filters {
    Filters {
        statuses: Vec::new(),
        assignees: Vec::new(),
        priorities: Vec::new(),
        due: DuePreset::Any,
    }
}

fn assignees() -> &'static [Person] {
    let people: &'static [Person; 7] = &PEOPLE;
    &people[..ASSIGNEE_COUNT]
}

fn includes_or_all<Value: PartialEq>(picked: &[Value], value: &Value) -> bool {
    let is_unfiltered = picked.is_empty();
    is_unfiltered || picked.contains(value)
}

fn matches_due(preset: DuePreset, due: Due) -> bool {
    match preset {
        DuePreset::Any => true,
        DuePreset::Overdue => due == Due::Overdue,
        DuePreset::ThisWeek => due == Due::ThisWeek,
        DuePreset::NextWeek => due == Due::NextWeek,
    }
}

fn matches(task: &Task, filters: &Filters) -> bool {
    let status_matches = includes_or_all(&filters.statuses, &task.status);
    let assignee_matches = includes_or_all(&filters.assignees, &task.assignee);
    let priority_matches = includes_or_all(&filters.priorities, &task.priority);
    let due_matches = matches_due(filters.due, task.due);
    let person_matches = status_matches && assignee_matches;
    let rest_matches = priority_matches && due_matches;
    person_matches && rest_matches
}

fn toggled<Value: PartialEq + Copy>(values: &[Value], value: Value) -> Vec<Value> {
    if values.contains(&value) {
        let kept = values.iter().filter(|candidate| **candidate != value);
        return kept.copied().collect();
    }
    let mut next = values.to_vec();
    next.push(value);
    next
}

fn count_where(predicate: impl Fn(&Task) -> bool) -> usize {
    TASKS.iter().filter(|task| predicate(task)).count()
}

fn result_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

fn preset_of_key(key: &str) -> Option<&'static Preset> {
    let mut presets = DUE_PRESETS.iter();
    presets.find(|preset| preset.key == key)
}

fn preset_of(value: DuePreset) -> &'static Preset {
    let mut presets = DUE_PRESETS.iter();
    let found = presets.find(|preset| preset.value == value);
    found.unwrap_or(&DUE_PRESETS[0])
}

fn active_filters_of(filters: &Filters) -> Vec<ActiveFilter> {
    let mut active = Vec::new();
    for status in &filters.statuses {
        active.push(ActiveFilter::Status(*status));
    }
    for person_id in &filters.assignees {
        let is_known = person_by_id(person_id).is_some();
        if !is_known {
            continue;
        }
        active.push(ActiveFilter::Assignee(person_id));
    }
    for priority in &filters.priorities {
        active.push(ActiveFilter::Priority(*priority));
    }
    let has_due = filters.due != DuePreset::Any;
    if has_due {
        active.push(ActiveFilter::Due);
    }
    active
}

fn filter_label_of(filter: ActiveFilter, due: DuePreset) -> String {
    match filter {
        ActiveFilter::Status(status) => status_meta_of(status).label.to_string(),
        ActiveFilter::Assignee(person_id) => {
            let person = person_by_id(person_id);
            let first_name = person.as_ref().map(first_name_of);
            first_name.unwrap_or_default().to_string()
        }
        ActiveFilter::Priority(priority) => {
            let label = priority_meta_of(priority).label;
            format!("{label} priority")
        }
        ActiveFilter::Due => preset_of(due).chip_label.to_string(),
    }
}

fn without(filters: &Filters, filter: ActiveFilter) -> Filters {
    let mut next = filters.clone();
    match filter {
        ActiveFilter::Status(status) => {
            next.statuses = toggled(&filters.statuses, status);
        }
        ActiveFilter::Assignee(person_id) => {
            next.assignees = toggled(&filters.assignees, person_id);
        }
        ActiveFilter::Priority(priority) => {
            next.priorities = toggled(&filters.priorities, priority);
        }
        ActiveFilter::Due => next.due = DuePreset::Any,
    }
    next
}

fn priority_values_of(priorities: &[PriorityId]) -> Vec<String> {
    let values = priorities
        .iter()
        .map(|priority| priority.value().to_string());
    values.collect()
}

fn priorities_of(values: &[String]) -> Vec<PriorityId> {
    let known = values.iter().filter_map(|value| priority_id_of(value));
    known.collect()
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

#[derive(Clone, PartialEq)]
struct ShownFilter {
    filter: ActiveFilter,
    label: String,
}

fn shown_filters_of(filters: &Filters) -> Vec<ShownFilter> {
    let active = active_filters_of(filters);
    let shown = active.into_iter().map(|filter| ShownFilter {
        filter,
        label: filter_label_of(filter, filters.due),
    });
    shown.collect()
}

fn layout_of(shown: &[ShownFilter]) -> String {
    let labels: Vec<&str> = shown.iter().map(|item| item.label.as_str()).collect();
    labels.join(" ")
}

struct FilterGroup {
    key: Key,
    title: &'static str,
    children: Vec<AnyElement>,
}

component!(FilterGroup);

impl FilterGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

impl ParentElement for FilterGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FilterGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title, children, ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mb_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .children(children)
    }
}

struct CheckRow {
    key: Key,
    is_checked: bool,
    count: usize,
    on_toggle: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(CheckRow);

impl CheckRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_checked: false,
            count: 0,
            on_toggle: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn is_checked(mut self, is_checked: bool) -> Self {
        self.is_checked = is_checked;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl ParentElement for CheckRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CheckRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_checked,
            count,
            on_toggle,
            children,
            ..
        } = self;

        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .mx_neg_2()
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_2p5()
                    .rounded(theme().radius_md)
                    .px_2()
                    .hover(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                Checkbox::new()
                    .id(id.clone())
                    .checked(is_checked)
                    .on_checked_change(move |_: bool| on_toggle.call(())),
            )
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .cursor_pointer()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .r#for(id)
                    .children(children)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count.to_string()),
                    ),
            )
    }
}

struct FilterChip {
    key: Key,
    shown: ShownFilter,
    filters: Signal<Filters>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FilterChip);

impl FilterChip {
    #[track_caller]
    pub fn new(
        shown: ShownFilter,
        filters: Signal<Filters>,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            shown,
            filters,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FilterChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            filters,
            presence,
            motion,
            ..
        } = self;

        let filters = filters;
        let presence = use_row_presence(window, cx, presence, motion);
        let filter = shown.filter;
        let remove = move |_| {
            let next = without(&filters.read(), filter);
            filters.set(next);
        };
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .look(
                        Look::new()
                            .h_6()
                            .gap_1()
                            .pr_0p5()
                            .pl_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .color(theme().primary)
                    .child(shown.label.clone())
                    .child(
                        html::button()
                            .look(remove_button_look())
                            .aria_label(format!("Remove the filter {}", shown.label))
                            .on_click(remove)
                            .child(XIcon::new().look(Look::new().size_3())),
                    ),
            )
            .carried(presence)
    }
}

struct FilterChips {
    key: Key,
    filters: Signal<Filters>,
}

component!(FilterChips);

impl FilterChips {
    #[track_caller]
    pub fn new(filters: Signal<Filters>) -> Self {
        Self {
            key: Key::here(),
            filters,
        }
    }
}

impl RenderOnce for FilterChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { filters, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let shown = shown_filters_of(&filters.read());
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&shown);
        slide.follow(&layout, &LAYOUT_SLIDE, reduces_motion);
        let chips = use_presence_list(
            window,
            cx,
            &shown,
            |item: &ShownFilter| item.filter,
            PresenceMode::PopLayout,
        );
        div()
            .look(Look::new().relative().flex().flex_wrap().gap_1())
            .role(Role::List)
            .aria_label("Active filters")
            .children(chips.rows().into_iter().map(|row| {
                FilterChip::new(row.item, filters, row.presence, variants)
                    .key(format!("{:?}", row.key))
            }))
    }
}

struct ActiveFilters {
    key: Key,
    filters: Signal<Filters>,
}

component!(ActiveFilters);

impl ActiveFilters {
    #[track_caller]
    pub fn new(filters: Signal<Filters>) -> Self {
        Self {
            key: Key::here(),
            filters,
        }
    }
}

impl RenderOnce for ActiveFilters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { filters, .. } = self;

        let has_filters = !active_filters_of(&filters.read()).is_empty();
        AnimatedSize::new().map(|parent| {
            if has_filters {
                return parent.child(FilterChips::new(filters));
            }
            parent.child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .py_1()
                            .text_size(px(13.0)),
                    )
                    .child("No filter: every task shows"),
            )
        })
    }
}

struct TaskFilters {
    key: Key,
}

component!(TaskFilters);

impl TaskFilters {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskFilters {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let filters = use_signal(window, cx, initial_filters);
        let current = filters.read().clone();
        let result_count = count_where(|task| matches(task, &current));
        let has_results = result_count > 0;
        let has_active = !active_filters_of(&current).is_empty();
        let result_value = count_value_of(result_count);
        let priority_values = priority_values_of(&current.priorities);
        let due_value = preset_of(current.due).key;
        let own_footer_look = cn([footer_look(), aside_surface_look()]);
        let change_priorities = {
            let filters = filters.clone();
            move |values: Vec<String>| {
                let priorities = priorities_of(&values);
                filters.write().priorities = priorities;
            }
        };
        let change_due = {
            let filters = filters.clone();
            move |value: String| {
                let preset = preset_of_key(&value);
                if let Some(preset) = preset {
                    filters.write().due = preset.value;
                }
            }
        };
        div()
            .look(Look::new().flex().min_h_full().flex_col())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().px_5().pt_5().pb_6())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                                    .child(AsideTitle::new().child("Filters"))
                                    .child(
                                        AsideDescription::new().child("Tasks of the Product team"),
                                    ),
                            )
                            .child(
                                AsideCloseButton::new()
                                    .look(Look::new().mt_neg_1().mr_neg_2())
                                    .label("Close filters"),
                            ),
                    )
                    .child(ActiveFilters::new(filters)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_6().px_5().pb_6())
                    .child(FilterGroup::new().title("Status").children(
                        STATUS_ORDER.into_iter().map(|status| {
                            CheckRow::new()
                                .key(status.value())
                                .is_checked(current.statuses.contains(&status))
                                .count(count_where(|task| task.status == status))
                                .on_toggle({
                                    let filters = filters.clone();
                                    let status = status.clone();
                                    move |()| {
                                        let next = toggled(&filters.read().statuses, status);
                                        filters.write().statuses = next;
                                    }
                                })
                                .child(MetaGlyph::new(status_meta_of(status)))
                                .child(status_meta_of(status).label)
                        }),
                    ))
                    .child(
                        FilterGroup::new()
                            .title("Assignee")
                            .children(assignees().iter().map(|person| {
                                CheckRow::new()
                                    .key(person.id)
                                    .is_checked(current.assignees.contains(&person.id))
                                    .count(count_where(|task| task.assignee == person.id))
                                    .on_toggle({
                                        let filters = filters.clone();
                                        let person = person.clone();
                                        move |()| {
                                            let next =
                                                toggled(&filters.read().assignees, person.id);
                                            filters.write().assignees = next;
                                        }
                                    })
                                    .child(PersonAvatar::new(*person).size(AvatarSize::Xs))
                                    .child(div().look(Look::new().truncate()).child(person.name))
                            })),
                    )
                    .child(
                        FilterGroup::new().title("Priority").child(
                            ToggleGroup::new()
                                .look(Look::new().grid().w_full().grid_cols(2).gap_1p5())
                                .multiple(true)
                                .value(priority_values)
                                .on_value_change(change_priorities)
                                .variant(ToggleVariant::Outline)
                                .size(ToggleSize::Sm)
                                .aria_label("Priority")
                                .children(PRIORITY_ORDER.into_iter().map(|priority| {
                                    ToggleGroupItem::new()
                                        .key(priority.value())
                                        .look(
                                            Look::new()
                                                .justify_start()
                                                .gap_2()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .value(priority.value())
                                        .child(MetaGlyph::new(priority_meta_of(priority)))
                                        .child(priority_meta_of(priority).label)
                                })),
                        ),
                    )
                    .child(
                        FilterGroup::new().title("Due date").child(
                            RadioGroup::new()
                                .look(Look::new().gap_0())
                                .value(due_value)
                                .on_value_change(change_due)
                                .children(DUE_PRESETS.iter().map(|preset| {
                                    html::label()
                                        .key(preset.key)
                                        .look(
                                            Look::new()
                                                .mx_neg_2()
                                                .flex()
                                                .h_8()
                                                .cursor_pointer()
                                                .items_center()
                                                .gap_2p5()
                                                .rounded(theme().radius_md)
                                                .px_2()
                                                .text_size(px(13.0))
                                                .hover(|look| {
                                                    look.bg(theme().foreground.opacity(0.03))
                                                }),
                                        )
                                        .child(RadioGroupItem::new().value(preset.key))
                                        .child(preset.label)
                                })),
                        ),
                    ),
            )
            .child(
                div()
                    .look(own_footer_look)
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .disabled(!has_active)
                            .on_click(move |_| filters.set(no_filters()))
                            .child("Clear all"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .disabled(!has_results)
                            .map(|parent| {
                                if has_results {
                                    return parent.child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_1())
                                            .child("Show")
                                            .child(MotionNumber::new().value(result_value))
                                            .child(result_label_of(result_count)),
                                    );
                                }
                                parent.child("No task matches")
                            }),
                    ),
            )
    }
}

fn task_filters(_: ()) -> AnyElement {
    TaskFilters::new().into_any_element()
}

pub struct Aside03 {
    key: Key,
}

component!(Aside03);
ndekoui_gpui::default_new!(Aside03);

#[allow(dead_code)]
impl Aside03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(task_filters).trigger_label("Open filters")
    }
}
