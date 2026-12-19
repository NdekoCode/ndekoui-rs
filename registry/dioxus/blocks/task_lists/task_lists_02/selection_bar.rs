use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleDashedIcon, UserIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::position::Side;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{PEOPLE, PRIORITIES, PriorityId, STATUSES, StatusId, Task};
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

/// The thin line between the bar's groups.
#[component]
fn BarDivider() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "bg-border mx-1 h-5 w-(--hairline)" }
    }
}

/// The floating bar that changes the status, priority or people of every
/// selected task at once. It rises in while `tasks` holds some.
#[component]
pub fn SelectionBar(
    tasks: Vec<Task>,
    on_status: EventHandler<StatusId>,
    on_priority: EventHandler<PriorityId>,
    on_assignee: EventHandler<(&'static str, bool)>,
    on_clear: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = bar_presence_of(should_reduce_motion());
    let is_shown = !tasks.is_empty();
    let presence = use_presence(is_shown, motion);
    // The bar keeps the last tasks while it leaves, as React's leaving bar
    // keeps its props.
    let mut kept_tasks = use_hook(|| CopyValue::new(Vec::<Task>::new()));
    if is_shown {
        kept_tasks.set(tasks);
    }
    if !presence.is_mounted() {
        return rsx! {};
    }
    let shown_tasks = kept_tasks.cloned();
    let count = shown_tasks.len();
    let count_value = count as f64;
    let shared_status = shared_status_of(&shown_tasks);
    let shared_priority = shared_priority_of(&shown_tasks);
    let pick_status = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_status.call(picked);
        }
    };
    let pick_priority = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_priority.call(picked);
        }
    };
    let trigger_class = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    rsx! {
        div {
            role: "toolbar",
            aria_label: "Edit the selected tasks",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: BAR_CLASS,
            span { class: "flex items-center gap-1 text-[13px] font-medium whitespace-nowrap",
                MotionNumber { value: count_value }
                "selected"
            }
            BarDivider {}
            DropdownMenu {
                DropdownMenuTrigger { aria_label: "Status", class: trigger_class.clone(),
                    CircleDashedIcon {}
                    span { class: "hidden @lg:inline", "Status" }
                }
                DropdownMenuContent { side: Side::Top, side_offset: 10.0, class: "w-48",
                    DropdownMenuRadioGroup { value: shared_status, on_value_change: pick_status,
                        for status in STATUSES {
                            DropdownMenuRadioItem {
                                key: "{status.id.value()}",
                                value: status.id.value(),
                                close_on_click: true,
                                StatusGlyph { status: status.id }
                                "{status.name}"
                            }
                        }
                    }
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { aria_label: "Priority", class: trigger_class.clone(),
                    PriorityGlyph {
                        priority: PriorityId::High,
                        class: "text-muted-foreground",
                    }
                    span { class: "hidden @lg:inline", "Priority" }
                }
                DropdownMenuContent { side: Side::Top, side_offset: 10.0, class: "w-44",
                    DropdownMenuRadioGroup {
                        value: shared_priority,
                        on_value_change: pick_priority,
                        for priority in PRIORITIES {
                            DropdownMenuRadioItem {
                                key: "{priority.id.value()}",
                                value: priority.id.value(),
                                close_on_click: true,
                                PriorityGlyph { priority: priority.id }
                                "{priority.name}"
                            }
                        }
                    }
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { aria_label: "Assignee", class: trigger_class,
                    UserIcon {}
                    span { class: "hidden @lg:inline", "Assignee" }
                }
                DropdownMenuContent { side: Side::Top, side_offset: 10.0, class: "w-52",
                    for person in PEOPLE {
                        DropdownMenuCheckboxItem {
                            key: "{person.id}",
                            checked: is_assigned_to_all(&shown_tasks, person.id),
                            on_checked_change: move |checked: bool| {
                                on_assignee.call((person.id, checked));
                            },
                            PersonAvatar { person }
                            "{person.name}"
                        }
                    }
                }
            }
            BarDivider {}
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| on_clear.call(()),
                "Clear"
                Kbd { class: "hidden @lg:inline-flex", "Esc" }
            }
        }
    }
}
