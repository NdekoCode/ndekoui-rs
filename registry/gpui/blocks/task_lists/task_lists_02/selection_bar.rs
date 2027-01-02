use gpui::{Empty, Role};
use ndekoui_gpui::icons::{CircleDashedIcon, UserIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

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

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_11()
        .max_w_full()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .py_1()
        .pl_4()
        .pr_1p5()
}

fn bar_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return BAR_FADE;
    }
    BAR_PRESENCE
}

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

struct BarDivider {
    key: Key,
}

component!(BarDivider);

impl BarDivider {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BarDivider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().border)
                    .mx_1()
                    .h_5()
                    .w(theme().hairline),
            )
            .data("aria-hidden", true)
    }
}

pub struct SelectionBar {
    key: Key,
    tasks: Vec<Task>,
    on_status: EventHandler<StatusId>,
    on_priority: EventHandler<PriorityId>,
    on_assignee: EventHandler<(&'static str, bool)>,
    on_clear: EventHandler<()>,
}

component!(SelectionBar);

#[allow(dead_code)]
impl SelectionBar {
    #[track_caller]
    pub fn new(tasks: Vec<Task>) -> Self {
        Self {
            key: Key::here(),
            tasks,
            on_status: Callback::new(|_| {}),
            on_priority: Callback::new(|_| {}),
            on_assignee: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn on_status(mut self, on_status: impl Fn(StatusId) + 'static) -> Self {
        self.on_status = Callback::new(on_status);
        self
    }

    pub fn on_priority(mut self, on_priority: impl Fn(PriorityId) + 'static) -> Self {
        self.on_priority = Callback::new(on_priority);
        self
    }

    pub fn on_assignee(mut self, on_assignee: impl Fn((&'static str, bool)) + 'static) -> Self {
        self.on_assignee = Callback::new(on_assignee);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SelectionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tasks,
            on_status,
            on_priority,
            on_assignee,
            on_clear,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = bar_presence_of(should_reduce_motion());
        let is_shown = !tasks.is_empty();
        let presence = use_presence(window, cx, is_shown, motion);
        let kept_tasks = use_hook(window, cx, || CopyValue::new(Vec::<Task>::new()));
        if is_shown {
            kept_tasks.set(tasks);
        }
        if !presence.is_mounted() {
            return Empty.into_any_element();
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
        let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        div()
            .look(cn([presence.look(), bar_look()]))
            .role(Role::Toolbar)
            .aria_label("Edit the selected tasks")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap(),
                    )
                    .child(MotionNumber::new().value(count_value))
                    .child("selected"),
            )
            .child(BarDivider::new())
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(trigger_look.clone())
                            .aria_label("Status")
                            .child(CircleDashedIcon::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(512.0), |look| look.block()),
                                    )
                                    .child("Status"),
                            ),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w_48())
                            .side(Side::Top)
                            .side_offset(10.0)
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(shared_status)
                                    .on_value_change(pick_status)
                                    .children(STATUSES.into_iter().map(|status| {
                                        DropdownMenuRadioItem::new()
                                            .key(status.id.value())
                                            .value(status.id.value())
                                            .close_on_click(true)
                                            .child(StatusGlyph::new(status.id))
                                            .child(status.name)
                                    })),
                            ),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(trigger_look.clone())
                            .aria_label("Priority")
                            .child(
                                PriorityGlyph::new(PriorityId::High)
                                    .look(Look::new().text_color(theme().muted_foreground)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(512.0), |look| look.block()),
                                    )
                                    .child("Priority"),
                            ),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(11.0)))
                            .side(Side::Top)
                            .side_offset(10.0)
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(shared_priority)
                                    .on_value_change(pick_priority)
                                    .children(PRIORITIES.into_iter().map(|priority| {
                                        DropdownMenuRadioItem::new()
                                            .key(priority.id.value())
                                            .value(priority.id.value())
                                            .close_on_click(true)
                                            .child(PriorityGlyph::new(priority.id))
                                            .child(priority.name)
                                    })),
                            ),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(trigger_look)
                            .aria_label("Assignee")
                            .child(UserIcon::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(512.0), |look| look.block()),
                                    )
                                    .child("Assignee"),
                            ),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(13.0)))
                            .side(Side::Top)
                            .side_offset(10.0)
                            .children(PEOPLE.into_iter().map(|person| {
                                DropdownMenuCheckboxItem::new()
                                    .key(person.id)
                                    .checked(is_assigned_to_all(&shown_tasks, person.id))
                                    .on_checked_change({
                                        let on_assignee = on_assignee.clone();
                                        let person = person.clone();
                                        move |checked: bool| {
                                            on_assignee.call((person.id, checked));
                                        }
                                    })
                                    .child(PersonAvatar::new(person))
                                    .child(person.name)
                            })),
                    ),
            )
            .child(BarDivider::new())
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_clear.call(()))
                    .child("Clear")
                    .child(
                        Kbd::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(512.0), |look| look.flex()),
                            )
                            .child("Esc"),
                    ),
            )
            .carried(presence)
            .into_any_element()
    }
}
