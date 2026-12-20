use leptos::prelude::*;
use ndekoui_leptos::icons::{FilterIcon, GaugeIcon, HashIcon, UserIcon, XIcon};
use ndekoui_leptos::position::Align;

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

const ACTIVE_COUNT: &str = "bg-primary/10 text-primary-ink -mr-1.5 inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs tabular-nums";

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

#[derive(Clone, Copy)]
enum FilterKey {
    Priority,
    Assignee,
    Label,
}

/// A value one of the submenus filters on.
#[derive(Clone, Copy)]
enum FilterValue {
    Priority(Priority),
    Assignee(&'static str),
    Label(LabelId),
}

/// What an option draws before its name.
#[derive(Clone, Copy)]
enum OptionGlyph {
    Dot(&'static str),
    Person(&'static str),
}

#[derive(Clone, Copy)]
struct FilterOption {
    value: FilterValue,
    label: &'static str,
    count: usize,
    glyph: OptionGlyph,
}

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

/// `filters` with `value` taken out when it is picked, added when it is not.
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

fn property_glyph_of(key: FilterKey) -> AnyView {
    match key {
        FilterKey::Priority => view! { <GaugeIcon /> }.into_any(),
        FilterKey::Assignee => view! { <UserIcon /> }.into_any(),
        FilterKey::Label => view! { <HashIcon /> }.into_any(),
    }
}

/// A dot in a glyph-sized box, in a priority's or a label's color.
#[component]
fn Dot(color: &'static str) -> impl IntoView {
    let dot_style = format!("background-color:{color}");
    view! {
        <span aria-hidden="true" class="flex size-4 items-center justify-center">
            <span style=dot_style class="size-2 rounded-full"></span>
        </span>
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> AnyView {
    match glyph {
        OptionGlyph::Dot(color) => view! { <Dot color=color /> }.into_any(),
        OptionGlyph::Person(name) => view! { <Avatar class="size-4" seed=name /> }.into_any(),
    }
}

fn option_item_of(
    option: FilterOption,
    filters: Signal<Filters>,
    on_change: Callback<Filters>,
) -> impl IntoView + use<> {
    let is_checked =
        Signal::derive(move || filters.with(|current| is_picked(current, option.value)));
    let toggle = move |_: bool| {
        let next = filters.with_untracked(|current| toggled_filters(current, option.value));
        on_change.run(next);
    };
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            {option_glyph_of(option.glyph)}
            <span class="min-w-0 flex-1 truncate">{option.label}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{option.count}</span>
        </DropdownMenuCheckboxItem>
    }
}

/// A property's values, drawn anew each time its submenu opens.
fn option_items(
    options: &[FilterOption],
    filters: Signal<Filters>,
    on_change: Callback<Filters>,
) -> impl IntoView + use<> {
    let shown = options.iter().copied();
    let items = shown.map(move |option| option_item_of(option, filters, on_change));
    items.collect_view()
}

fn property_menu_of(
    property: FilterProperty,
    filters: Signal<Filters>,
    on_change: Callback<Filters>,
) -> impl IntoView + use<> {
    let key = property.key;
    let label = property.label;
    let options = property.options;
    let picked_count =
        Signal::derive(move || filters.with(|current| picked_count_of(current, key)));
    let has_picked = Signal::derive(move || picked_count.get() > 0);
    view! {
        <DropdownMenuSub>
            <DropdownMenuSubTrigger>
                {property_glyph_of(key)}
                <span class="flex-1">{label}</span>
                <Show when=move || has_picked.get()>
                    <Kbd class="mr-1">{move || picked_count.get()}</Kbd>
                </Show>
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent class="w-56">
                {option_items(&options, filters, on_change)}
            </DropdownMenuSubContent>
        </DropdownMenuSub>
    }
}

/// The filter submenus, one per property.
fn property_menus(
    tasks: Signal<Vec<Task>>,
    filters: Signal<Filters>,
    on_change: Callback<Filters>,
) -> impl IntoView {
    let properties = tasks.with(|all| filter_properties_of(all));
    let shown = properties.into_iter();
    let menus = shown.map(move |property| property_menu_of(property, filters, on_change));
    menus.collect_view()
}

/// One row per property, a submenu of values that apply at once, and Clear
/// filters last.
#[component]
pub fn FilterMenu(
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] filters: Signal<Filters>,
    on_change: Callback<Filters>,
) -> impl IntoView {
    let active_count = Signal::derive(move || filters.with(active_filter_count_of));
    let has_filters = Signal::derive(move || active_count.get() > 0);
    let is_clear_disabled = Signal::derive(move || !has_filters.get());
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <FilterIcon />
                "Filter"
                <Show when=move || has_filters.get()>
                    <span class=ACTIVE_COUNT>
                        {move || active_count.get()}
                        <span class="sr-only">" active"</span>
                    </span>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-52">
                {move || property_menus(tasks, filters, on_change)}
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    disabled=is_clear_disabled
                    on_click=move |_| on_change.run(Filters::default())
                >
                    <XIcon />
                    "Clear filters"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
