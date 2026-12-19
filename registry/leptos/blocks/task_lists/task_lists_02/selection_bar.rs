use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleDashedIcon, UserIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{
    PEOPLE, PRIORITIES, Person, Priority, PriorityId, STATUSES, Status, StatusId, Task,
};
use super::task_glyphs::{PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_model::{priority_id_of, status_id_of};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const BAR_ENTER: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

const BAR_EXIT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const BAR_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(12.0),
        scale: Some(0.97),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    transition: BAR_ENTER,
    delay: 0.0,
    exit_transition: BAR_EXIT,
    exit_delay: 0.0,
};

const BAR_FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const BAR_FADE: PresenceMotion = PresenceMotion {
    initial: BAR_FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: BAR_FADE_HIDDEN,
    transition: BAR_ENTER,
    delay: 0.0,
    exit_transition: BAR_EXIT,
    exit_delay: 0.0,
};

const BAR_CLASS: &str = "surface-raised pointer-events-auto flex h-11 max-w-full items-center gap-0.5 rounded-full py-1 ps-4 pe-1.5";

fn bar_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return BAR_FADE;
    }
    BAR_PRESENCE
}

/// The value every task shares, or nothing when they differ.
fn shared_value_of(values: &[&'static str]) -> &'static str {
    let Some(first) = values.first() else {
        return "";
    };
    let is_shared = values.iter().all(|value| value == first);
    if is_shared {
        return first;
    }
    ""
}

fn shared_status_of(tasks: &[Task]) -> String {
    let statuses = tasks.iter().map(|task| task.status.value());
    let values: Vec<&'static str> = statuses.collect();
    shared_value_of(&values).to_string()
}

fn shared_priority_of(tasks: &[Task]) -> String {
    let priorities = tasks.iter().map(|task| task.priority.value());
    let values: Vec<&'static str> = priorities.collect();
    shared_value_of(&values).to_string()
}

fn is_assigned_to_all(tasks: &[Task], person_id: &'static str) -> bool {
    let mut each = tasks.iter();
    each.all(|task| task.assignee_ids.contains(&person_id))
}

/// The tasks while some are selected; the last ones while the bar leaves,
/// as React's leaving bar keeps its props.
fn kept_tasks_of(current: Vec<Task>, previous: Option<&Vec<Task>>) -> Vec<Task> {
    if !current.is_empty() {
        return current;
    }
    previous.cloned().unwrap_or_default()
}

/// The thin line between the bar's groups.
#[component]
fn BarDivider() -> impl IntoView {
    view! { <span aria-hidden="true" class="bg-border mx-1 h-5 w-(--hairline)"></span> }
}

fn status_item_of(status: Status) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=status.id.value() close_on_click=true>
            <StatusGlyph status=status.id />
            {status.name}
        </DropdownMenuRadioItem>
    }
}

/// The menu's statuses, drawn anew each time the menu opens.
fn status_items() -> impl IntoView {
    let items = STATUSES.into_iter().map(status_item_of);
    items.collect_view()
}

fn priority_item_of(priority: Priority) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=priority.id.value() close_on_click=true>
            <PriorityGlyph priority=priority.id />
            {priority.name}
        </DropdownMenuRadioItem>
    }
}

/// The menu's priorities, drawn anew each time the menu opens.
fn priority_items() -> impl IntoView {
    let items = PRIORITIES.into_iter().map(priority_item_of);
    items.collect_view()
}

fn person_item_of(
    person: Person,
    tasks: Memo<Vec<Task>>,
    on_assignee: Callback<(&'static str, bool)>,
) -> impl IntoView + use<> {
    let is_checked = Signal::derive(move || tasks.with(|all| is_assigned_to_all(all, person.id)));
    let toggle = move |checked: bool| on_assignee.run((person.id, checked));
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            <PersonAvatar person=person />
            {person.name}
        </DropdownMenuCheckboxItem>
    }
}

/// The menu's people, drawn anew each time the menu opens.
fn person_items(
    tasks: Memo<Vec<Task>>,
    on_assignee: Callback<(&'static str, bool)>,
) -> impl IntoView {
    let items = PEOPLE
        .into_iter()
        .map(move |person| person_item_of(person, tasks, on_assignee));
    items.collect_view()
}

/// The floating bar that changes the status, priority or people of every
/// selected task at once. It rises in while `tasks` holds some.
#[component]
pub fn SelectionBar(
    #[prop(into)] tasks: Signal<Vec<Task>>,
    on_status: Callback<StatusId>,
    on_priority: Callback<PriorityId>,
    on_assignee: Callback<(&'static str, bool)>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || bar_presence_of(should_reduce_motion.get()));
    let is_shown = Signal::derive(move || tasks.with(|selected| !selected.is_empty()));
    let presence = use_presence(is_shown, motion);
    let shown_tasks =
        Memo::new(move |previous: Option<&Vec<Task>>| kept_tasks_of(tasks.get(), previous));
    let count = Signal::derive(move || {
        let total = shown_tasks.with(Vec::len);
        total as f64
    });
    let shared_status = Signal::derive(move || shown_tasks.with(|all| shared_status_of(all)));
    let shared_priority = Signal::derive(move || shown_tasks.with(|all| shared_priority_of(all)));
    let pick_status = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_status.run(picked);
        }
    };
    let pick_priority = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_priority.run(picked);
        }
    };
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let trigger_class = StoredValue::new(trigger_variants);
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                role="toolbar"
                aria-label="Edit the selected tasks"
                style=move || presence.style()
                node_ref=presence.node()
                class=BAR_CLASS
            >
                <span class="flex items-center gap-1 text-[13px] font-medium whitespace-nowrap">
                    <MotionNumber value=count />
                    "selected"
                </span>
                <BarDivider />
                <DropdownMenu>
                    <DropdownMenuTrigger
                        attr:aria-label="Status"
                        class=trigger_class.get_value()
                    >
                        <CircleDashedIcon />
                        <span class="hidden @lg:inline">"Status"</span>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side=Side::Top side_offset=10.0 class="w-48">
                        <DropdownMenuRadioGroup value=shared_status on_value_change=pick_status>
                            {status_items()}
                        </DropdownMenuRadioGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        attr:aria-label="Priority"
                        class=trigger_class.get_value()
                    >
                        <PriorityGlyph priority=PriorityId::High class="text-muted-foreground" />
                        <span class="hidden @lg:inline">"Priority"</span>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side=Side::Top side_offset=10.0 class="w-44">
                        <DropdownMenuRadioGroup
                            value=shared_priority
                            on_value_change=pick_priority
                        >
                            {priority_items()}
                        </DropdownMenuRadioGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
                <DropdownMenu>
                    <DropdownMenuTrigger attr:aria-label="Assignee" class=trigger_class.get_value()>
                        <UserIcon />
                        <span class="hidden @lg:inline">"Assignee"</span>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side=Side::Top side_offset=10.0 class="w-52">
                        {person_items(shown_tasks, on_assignee)}
                    </DropdownMenuContent>
                </DropdownMenu>
                <BarDivider />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_clear.run(())
                >
                    "Clear"
                    <Kbd class="hidden @lg:inline-flex">"Esc"</Kbd>
                </Button>
            </div>
        </Show>
    }
}
