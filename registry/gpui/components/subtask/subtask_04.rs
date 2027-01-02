use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::UserIcon;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::parts::motion_parts::Swap;
use super::parts::people::{PEOPLE, person_of};
use super::parts::subtask_data::{Subtask, first_subtasks, key_of};
use super::parts::subtask_parts::{
    PersonAvatar, STATUSES, StatusGlyph, StatusId, status_id_of, status_of,
};

const FIRST_COUNT: usize = 6;

const UNASSIGNED: &str = "unassigned";

fn row_button_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn empty_face_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.3))
        .text_color(theme().muted_foreground)
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_dashed()
}

fn segment_look() -> Look {
    Look::new()
        .h_1p5()
        .flex_1()
        .rounded_full()
        .opacity(0.8)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn patched(subtasks: &[Subtask], subtask_id: &str, change: impl Fn(&mut Subtask)) -> Vec<Subtask> {
    let mut next = subtasks.to_vec();
    let found = next.iter_mut().find(|subtask| subtask.id == subtask_id);
    if let Some(subtask) = found {
        change(subtask);
    }
    next
}

fn assignee_id_of(value: &str) -> Option<&'static str> {
    if value == UNASSIGNED {
        return None;
    }
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == value);
    found.map(|person| person.id)
}

fn assignee_name_of(assignee_id: Option<&'static str>) -> &'static str {
    let Some(assignee_id) = assignee_id else {
        return "nobody";
    };
    person_of(assignee_id).name
}

fn assignee_value_of(assignee_id: Option<&'static str>) -> &'static str {
    assignee_id.unwrap_or(UNASSIGNED)
}

fn status_label_of(subtask: &Subtask) -> String {
    let name = status_of(subtask.status).name;
    format!("Status of {}: {name}. Change status", subtask.title)
}

fn assignee_label_of(subtask: &Subtask) -> String {
    let name = assignee_name_of(subtask.assignee_id);
    format!("{} is assigned to {name}. Change assignee", subtask.title)
}

fn count_with(subtasks: &[Subtask], status: StatusId) -> usize {
    subtasks
        .iter()
        .filter(|subtask| subtask.status == status)
        .count()
}

fn summary_of(subtasks: &[Subtask]) -> String {
    let mut phrases = Vec::new();
    for status in STATUSES {
        let count = count_with(subtasks, status.id);
        if count == 0 {
            continue;
        }
        let name = status.name.to_lowercase();
        phrases.push(format!("{count} {name}"));
    }
    phrases.join(", ")
}

fn segment_style_of(status: StatusId) -> Look {
    let color = status_of(status).color;
    Look::new().bg(css_color(color))
}

fn title_look_of(status: StatusId) -> Look {
    let is_finished = status == StatusId::Done;
    if is_finished {
        return cn([
            title_look(),
            Look::new().text_color(theme().muted_foreground),
        ]);
    }
    title_look()
}

fn status_trigger_look() -> Look {
    cn([row_button_look(), Look::new().size_7()])
}

fn assignee_trigger_look() -> Look {
    cn([row_button_look(), Look::new().size_7().rounded_full()])
}

struct StatusMenu {
    key: Key,
    subtask: Subtask,
    on_pick: EventHandler<StatusId>,
}

component!(StatusMenu);

impl StatusMenu {
    #[track_caller]
    pub fn new(subtask: Subtask) -> Self {
        Self {
            key: Key::here(),
            subtask,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(StatusId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for StatusMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subtask, on_pick, ..
        } = self;

        let status = subtask.status;
        let status_key = status.value();
        let pick = move |value: String| {
            let picked = status_id_of(&value);
            if let Some(picked) = picked {
                on_pick.call(picked);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(status_trigger_look())
                    .aria_label(status_label_of(&subtask))
                    .child(
                        Swap::new()
                            .swap_key(status_key)
                            .content(move || StatusGlyph::new(status)),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .child(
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

fn assignee_face_of(assignee_id: Option<&'static str>) -> AnyElement {
    let Some(assignee_id) = assignee_id else {
        return div()
            .look(empty_face_look())
            .child(UserIcon::new().look(Look::new().size_3()))
            .into_any_element();
    };
    PersonAvatar::new(person_of(assignee_id)).into_any_element()
}

struct AssigneeMenu {
    key: Key,
    subtask: Subtask,
    on_pick: EventHandler<Option<&'static str>>,
}

component!(AssigneeMenu);

impl AssigneeMenu {
    #[track_caller]
    pub fn new(subtask: Subtask) -> Self {
        Self {
            key: Key::here(),
            subtask,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for AssigneeMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subtask, on_pick, ..
        } = self;

        let value = assignee_value_of(subtask.assignee_id);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(assignee_trigger_look())
                    .aria_label(assignee_label_of(&subtask))
                    .child(
                        Swap::new()
                            .swap_key(value)
                            .content(move || assignee_face_of(subtask.assignee_id)),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_48())
                    .align(Align::End)
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(value)
                            .on_value_change(move |next: String| {
                                on_pick.call(assignee_id_of(&next))
                            })
                            .child(
                                DropdownMenuRadioItem::new()
                                    .value(UNASSIGNED)
                                    .close_on_click(true)
                                    .child(assignee_face_of(None))
                                    .child("No assignee"),
                            )
                            .children(PEOPLE.into_iter().map(|person| {
                                DropdownMenuRadioItem::new()
                                    .key(person.id)
                                    .value(person.id)
                                    .close_on_click(true)
                                    .child(PersonAvatar::new(person))
                                    .child(person.name)
                            })),
                    ),
            )
    }
}

struct StatusBreakdown {
    key: Key,
    subtasks: Vec<Subtask>,
}

component!(StatusBreakdown);

impl StatusBreakdown {
    #[track_caller]
    pub fn new(subtasks: Vec<Subtask>) -> Self {
        Self {
            key: Key::here(),
            subtasks,
        }
    }
}

impl RenderOnce for StatusBreakdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { subtasks, .. } = self;

        let summary = summary_of(&subtasks);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().gap_0p5())
                    .data("aria-hidden", true)
                    .children(subtasks.into_iter().map(|subtask| {
                        div()
                            .id(subtask.id.clone())
                            .look(cn([segment_style_of(subtask.status), segment_look()]))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(summary),
            )
    }
}

pub struct Subtask04 {
    key: Key,
}

component!(Subtask04);
ndekoui_gpui::default_new!(Subtask04);

#[allow(dead_code)]
impl Subtask04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let subtasks = use_signal(window, cx, || first_subtasks(FIRST_COUNT));
        let shown = subtasks();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Sub-tasks with status")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().px_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(StatusBreakdown::new(shown.clone())),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().flex_col())
                    .role(Role::List)
                    .children(shown.into_iter().map(|subtask| {
                        div()
                            .id(subtask.id.clone())
                            .look(
                                Look::new()
                                    .flex()
                                    .h_10()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .px_1(),
                            )
                            .child(StatusMenu::new(subtask.clone()).on_pick({
                                let subtask_id = subtask.id.clone();
                                {
                                    let subtasks = subtasks.clone();
                                    move |status: StatusId| {
                                        let change = move |picked: &mut Subtask| {
                                            picked.status = status;
                                        };
                                        let next = patched(&subtasks.peek(), &subtask_id, change);
                                        subtasks.set(next);
                                    }
                                }
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_16()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(key_of(subtask.number)),
                            )
                            .child(
                                div()
                                    .look(title_look_of(subtask.status))
                                    .child(subtask.title.clone()),
                            )
                            .child(AssigneeMenu::new(subtask.clone()).on_pick({
                                let subtask_id = subtask.id.clone();
                                {
                                    let subtasks = subtasks.clone();
                                    move |assignee_id: Option<&'static str>| {
                                        let change = move |picked: &mut Subtask| {
                                            picked.assignee_id = assignee_id;
                                        };
                                        let next = patched(&subtasks.peek(), &subtask_id, change);
                                        subtasks.set(next);
                                    }
                                }
                            }))
                    })),
            )
    }
}
