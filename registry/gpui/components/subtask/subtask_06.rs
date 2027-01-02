use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::people::person_of;
use super::parts::subtask_data::{Subtask, done_count_of, is_done, subtasks, with_toggled};
use super::parts::subtask_parts::{PersonAvatar, SegmentMeter, StrikeTitle};

fn header_button_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .size_4()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn row_label_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn states_of(subtasks: &[Subtask]) -> Vec<bool> {
    let states = subtasks.iter().map(is_done);
    states.collect()
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

struct ChecklistRow {
    key: Key,
    subtask: Subtask,
    on_toggle: EventHandler<String>,
}

component!(ChecklistRow);

impl ChecklistRow {
    #[track_caller]
    pub fn new(subtask: Subtask) -> Self {
        Self {
            key: Key::here(),
            subtask,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ChecklistRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subtask, on_toggle, ..
        } = self;

        let is_checked = is_done(&subtask);
        let id = subtask.id.clone();
        let avatar = subtask.assignee_id.map(|assignee_id| {
            PersonAvatar::new(person_of(assignee_id))
                .look(Look::new().ml_auto())
                .into_any_element()
        });
        div().child(
            html::label()
                .look(row_label_look())
                .child(
                    Checkbox::new()
                        .checked(is_checked)
                        .on_checked_change(move |_| on_toggle.call(id.clone())),
                )
                .child(
                    StrikeTitle::new()
                        .title(subtask.title.clone())
                        .is_done(is_checked),
                )
                .children(avatar),
        )
    }
}

pub struct Subtask06 {
    key: Key,
}

component!(Subtask06);
ndekoui_gpui::default_new!(Subtask06);

#[allow(dead_code)]
impl Subtask06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let all_subtasks = use_signal(window, cx, subtasks);
        let is_open = use_signal(window, cx, || false);
        let open = is_open();
        let motion = height_presence_of(should_reduce_motion());
        let list = use_presence(window, cx, open, motion);
        let shown = all_subtasks();
        let done_count = done_count_of(&shown);
        let total = shown.len();
        let states = states_of(&shown);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.025))
                    .w_full()
                    .max_w(rems(28.0))
                    .rounded(theme().radius_xl)
                    .p_1(),
            )
            .role(Role::Region)
            .aria_label("Sub-tasks")
            .child(
                html::button()
                    .look(header_button_look())
                    .aria_expanded(open)
                    .on_click({
                        let open = open.clone();
                        move |_| is_open.set(!open)
                    })
                    .child(
                        div()
                            .look(Look::new().flex().w_full().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Sub-tasks"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(RollingCount::new().value(done_count))
                                    .child(format!(" of {total} done")),
                            )
                            .child(ChevronDownIcon::new().look(chevron_look_of(open))),
                    )
                    .child(SegmentMeter::new(states).look(Look::new().w_full())),
            )
            .child(div().when(list.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), list.look()]))
                        .role(Role::List)
                        .children(shown.into_iter().map(|subtask| {
                            ChecklistRow::new(subtask.clone())
                                .key(subtask.id.clone())
                                .on_toggle({
                                    let all_subtasks = all_subtasks.clone();
                                    move |subtask_id: String| {
                                        let next = with_toggled(&all_subtasks.peek(), &subtask_id);
                                        all_subtasks.set(next);
                                    }
                                })
                        }))
                        .carried(list),
                )
            }))
    }
}
