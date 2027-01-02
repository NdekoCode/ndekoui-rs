use ndekoui_gpui::icons::UserRoundPlusIcon;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{PEOPLE, PRIORITIES, Person, PriorityId, STATUSES, StatusId};
use super::motion_parts::Swap;
use super::task_glyphs::{PeopleStack, PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_grid::{cell_trigger_look, hover_only_look};
use super::task_model::{
    people_of, people_sentence_of, priority_id_of, priority_of, status_id_of, status_of,
    toggled_ids,
};

fn status_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("Status: {name}. Change status")
}

pub struct StatusPicker {
    key: Key,
    status: StatusId,
    on_change: EventHandler<StatusId>,
}

component!(StatusPicker);

#[allow(dead_code)]
impl StatusPicker {
    #[track_caller]
    pub fn new(status: StatusId) -> Self {
        Self {
            key: Key::here(),
            status,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(StatusId) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for StatusPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status, on_change, ..
        } = self;

        let status_key = status.value();
        let pick = move |value: String| {
            let picked = status_id_of(&value);
            if let Some(picked) = picked {
                on_change.call(picked);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cell_trigger_look())
                    .aria_label(status_label_of(status))
                    .child(
                        Swap::new()
                            .swap_key(status_key)
                            .content(move || StatusGlyph::new(status)),
                    ),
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

fn priority_swap_look_of(priority: PriorityId) -> Look {
    let is_unset = priority == PriorityId::None;
    if is_unset {
        return hover_only_look();
    }
    Look::new()
}

pub struct PriorityPicker {
    key: Key,
    priority: PriorityId,
    on_change: EventHandler<PriorityId>,
}

component!(PriorityPicker);

#[allow(dead_code)]
impl PriorityPicker {
    #[track_caller]
    pub fn new(priority: PriorityId) -> Self {
        Self {
            key: Key::here(),
            priority,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(PriorityId) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PriorityPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            priority,
            on_change,
            ..
        } = self;

        let priority_key = priority.value();
        let pick = move |value: String| {
            let picked = priority_id_of(&value);
            if let Some(picked) = picked {
                on_change.call(picked);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cell_trigger_look())
                    .aria_label(priority_label_of(priority))
                    .child(
                        Swap::new()
                            .look(priority_swap_look_of(priority))
                            .swap_key(priority_key)
                            .content(move || PriorityGlyph::new(priority)),
                    ),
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

fn assignee_label_of(people: &[Person]) -> String {
    let names = people.iter().map(|person| person.name);
    let names: Vec<&str> = names.collect();
    let sentence = people_sentence_of(&names);
    format!("Assigned to {sentence}. Change assignees")
}

fn assignee_face_of(people: Vec<Person>) -> AnyElement {
    if people.is_empty() {
        let icon_look = cn([
            Look::new().text_color(theme().muted_foreground).size_4(),
            hover_only_look(),
        ]);
        return UserRoundPlusIcon::new().look(icon_look).into_any_element();
    }
    PeopleStack::new(people).into_any_element()
}

pub struct AssigneePicker {
    key: Key,
    assignee_ids: Vec<&'static str>,
    on_change: EventHandler<Vec<&'static str>>,
}

component!(AssigneePicker);

#[allow(dead_code)]
impl AssigneePicker {
    #[track_caller]
    pub fn new(assignee_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            assignee_ids,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Vec<&'static str>) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for AssigneePicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            assignee_ids,
            on_change,
            ..
        } = self;

        let assignees = people_of(&assignee_ids);
        let label = assignee_label_of(&assignees);
        let trigger_look = cn([cell_trigger_look(), Look::new().w_auto().min_w_7().px_1()]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(label)
                    .child(assignee_face_of(assignees)),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .align(Align::End)
                    .children(PEOPLE.into_iter().map(|person| {
                        DropdownMenuCheckboxItem::new()
                            .key(person.id)
                            .checked(assignee_ids.contains(&person.id))
                            .on_checked_change({
                                let current_ids = assignee_ids.clone();
                                {
                                    let on_change = on_change.clone();
                                    let person = person.clone();
                                    move |checked: bool| {
                                        let next = toggled_ids(&current_ids, person.id, checked);
                                        on_change.call(next);
                                    }
                                }
                            })
                            .child(PersonAvatar::new(person))
                            .child(person.name)
                    })),
            )
    }
}
