use std::collections::HashMap;

use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleDashedIcon, HashIcon, LayersIcon, ListFilterIcon, UserIcon, UserRoundIcon, XIcon,
};
use ndekoui_leptos::position::Align;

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

const ACTIVE_COUNT: &str = "bg-primary/10 text-primary-ink -me-1.5 inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs";

/// What an option draws before its name.
#[derive(Clone, Copy)]
enum OptionGlyph {
    Status(StatusId),
    Priority(PriorityId),
    Person(Person),
    NoAssignee,
    Label(&'static str),
    Kind(IssueTypeId),
}

#[derive(Clone, Copy)]
struct FilterOption {
    value: &'static str,
    label: &'static str,
    glyph: OptionGlyph,
    count: usize,
}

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

fn property_glyph_of(key: FilterKey) -> AnyView {
    match key {
        FilterKey::Status => view! { <CircleDashedIcon /> }.into_any(),
        FilterKey::Priority => {
            view! { <PriorityGlyph priority=PriorityId::High class="text-muted-foreground" /> }
                .into_any()
        }
        FilterKey::Assignee => view! { <UserIcon /> }.into_any(),
        FilterKey::Label => view! { <HashIcon /> }.into_any(),
        FilterKey::Kind => view! { <LayersIcon /> }.into_any(),
    }
}

/// The dot a label option shows in its color.
#[component]
fn LabelDot(color: &'static str) -> impl IntoView {
    let dot_style = format!("background-color:{color}");
    view! {
        <span aria-hidden="true" style=dot_style class="mx-1 size-2 shrink-0 rounded-full"></span>
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> AnyView {
    match glyph {
        OptionGlyph::Status(status) => view! { <StatusGlyph status=status /> }.into_any(),
        OptionGlyph::Priority(priority) => view! { <PriorityGlyph priority=priority /> }.into_any(),
        OptionGlyph::Person(person) => {
            view! { <PersonAvatar person=person class="size-4 text-[8px]" /> }.into_any()
        }
        OptionGlyph::NoAssignee => view! { <UserRoundIcon /> }.into_any(),
        OptionGlyph::Label(color) => view! { <LabelDot color=color /> }.into_any(),
        OptionGlyph::Kind(kind) => view! { <IssueTypeGem kind=kind /> }.into_any(),
    }
}

fn option_item_of(
    key: FilterKey,
    option: FilterOption,
    filters: Signal<Filters>,
    on_toggle: Callback<(FilterKey, &'static str, bool)>,
) -> impl IntoView + use<> {
    let is_checked =
        Signal::derive(move || filters.with(|current| current.values(key).contains(&option.value)));
    let toggle = move |checked: bool| on_toggle.run((key, option.value, checked));
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            {option_glyph_of(option.glyph)}
            <span class="min-w-0 flex-1 truncate">{option.label}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{option.count}</span>
        </DropdownMenuCheckboxItem>
    }
}

/// A property's options, drawn anew each time its submenu opens.
fn option_items(
    key: FilterKey,
    options: &[FilterOption],
    filters: Signal<Filters>,
    on_toggle: Callback<(FilterKey, &'static str, bool)>,
) -> impl IntoView + use<> {
    let shown = options.iter().copied();
    let items = shown.map(move |option| option_item_of(key, option, filters, on_toggle));
    items.collect_view()
}

fn property_menu_of(
    property: FilterProperty,
    filters: Signal<Filters>,
    on_toggle: Callback<(FilterKey, &'static str, bool)>,
) -> impl IntoView + use<> {
    let key = property.key;
    let options = property.options;
    let selected_count = Signal::derive(move || filters.with(|current| current.values(key).len()));
    let has_selection = Signal::derive(move || selected_count.get() > 0);
    view! {
        <DropdownMenuSub>
            <DropdownMenuSubTrigger>
                {property_glyph_of(key)}
                <span class="flex-1">{property.label}</span>
                <Show when=move || has_selection.get()>
                    <Kbd>{move || selected_count.get()}</Kbd>
                </Show>
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent class="w-56">
                {option_items(key, &options, filters, on_toggle)}
            </DropdownMenuSubContent>
        </DropdownMenuSub>
    }
}

/// The filter submenus, one per property.
fn property_menus(
    tasks: Signal<Vec<Task>>,
    filters: Signal<Filters>,
    on_toggle: Callback<(FilterKey, &'static str, bool)>,
) -> impl IntoView {
    let properties = tasks.with(|all| filter_properties_of(all));
    let shown = properties.into_iter();
    let menus = shown.map(move |property| property_menu_of(property, filters, on_toggle));
    menus.collect_view()
}

/// The menu that narrows the list by status, priority, people, label
/// or type, with a count of each value.
#[component]
pub fn FilterMenu(
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] filters: Signal<Filters>,
    on_toggle: Callback<(FilterKey, &'static str, bool)>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let active_count = Signal::derive(move || filters.with(active_filter_count_of));
    let active_value = Signal::derive(move || active_count.get() as f64);
    let has_active = Signal::derive(move || active_count.get() > 0);
    let is_clear_disabled = Signal::derive(move || !has_active.get());
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <ListFilterIcon />
                "Filter"
                <Show when=move || has_active.get()>
                    <span class=ACTIVE_COUNT>
                        <MotionNumber value=active_value />
                        <span class="sr-only">" active"</span>
                    </span>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-52">
                {move || property_menus(tasks, filters, on_toggle)}
                <DropdownMenuSeparator />
                <DropdownMenuItem disabled=is_clear_disabled on_click=move |_| on_clear.run(())>
                    <XIcon />
                    "Clear filters"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
