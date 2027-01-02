use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CalendarIcon, FeatherIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::{rise_presence_of, row_presence_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{CALL_TITLE, Note, Owner, Todo, summary_text_of};
use super::session::{DoneBy, DoneByMap};

fn page_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(768.0), |look| look.p_6())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn pill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_6()
        .flex_shrink_0()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
}

fn todo_text_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(rems(1.375))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn checkbox_look() -> Look {
    Look::new()
        .mt_0p5()
        .flex()
        .size(px(18.0))
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.97))
}

fn undo_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TodoItem {
    todo: Todo,
    done_by: Option<DoneBy>,
}

fn todo_items_of(todos: &[Todo], done_by: &DoneByMap) -> Vec<TodoItem> {
    let items = todos.iter().map(|todo| TodoItem {
        todo: *todo,
        done_by: done_by.get(todo.id).copied(),
    });
    items.collect()
}

fn key_of_note(note: &Note) -> &'static str {
    note.id
}

fn key_of_todo(item: &TodoItem) -> &'static str {
    item.todo.id
}

fn todo_text_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through();
    }
    Look::new().text_color(theme().foreground)
}

fn mode_word_of(is_ended: bool) -> &'static str {
    if is_ended {
        return "Summary of the call";
    }
    "Live notes"
}

struct OwnerMark {
    key: Key,
    owner: Owner,
}

component!(OwnerMark);

impl OwnerMark {
    #[track_caller]
    pub fn new(owner: Owner) -> Self {
        Self {
            key: Key::here(),
            owner,
        }
    }
}

impl RenderOnce for OwnerMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { owner, .. } = self;

        if owner.is_assistant {
            return div()
                .look(
                    Look::new()
                        .gem_plate(theme().primary)
                        .flex()
                        .size_4()
                        .items_center()
                        .justify_center()
                        .rounded_full(),
                )
                .data("aria-hidden", true)
                .child(FeatherIcon::new().look(Look::new().size_2p5()))
                .into_any_element();
        }
        Avatar::new()
            .look(Look::new().size_4())
            .seed(owner.name)
            .into_any_element()
    }
}

struct EmptyLine {
    key: Key,
    text: &'static str,
}

component!(EmptyLine);

impl EmptyLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for EmptyLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .py_1p5()
                    .text_size(px(13.0)),
            )
            .child(text)
    }
}

struct NoteRow {
    key: Key,
    note: Note,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(note: Note, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            note,
            presence,
            motion,
        }
    }
}

impl RenderOnce for NoteRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            note,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let text = note.text;

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .gap_2p5()
                            .py_1p5()
                            .text_size(px(13.0))
                            .line_height(relative(1.375)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.4))
                                    .mt(px(7.0))
                                    .size_1()
                                    .flex_shrink_0()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(text),
            )
            .carried(presence)
    }
}

struct TodoRow {
    key: Key,
    item: TodoItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<&'static str>,
}

component!(TodoRow);

impl TodoRow {
    #[track_caller]
    pub fn new(item: TodoItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TodoRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let todo = item.todo;
        let is_done = item.done_by.is_some();
        let is_by_assistant = item.done_by == Some(DoneBy::Assistant);
        let checked = is_done.to_string();
        let text_look = cn([todo_text_look(), todo_text_of(is_done)]);
        let due_look = cn([
            pill_look(),
            Look::new().text_color(theme().muted_foreground).tabular(),
        ]);
        let text = todo.text;
        let owner_name = todo.owner.name;
        let due = todo.due;
        let toggle = {
            let todo = todo.clone();
            move |_: ClickEvent| on_toggle.call(todo.id)
        };

        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_x_2p5()
                            .gap_y_1()
                            .py_1p5(),
                    )
                    .child(
                        html::button()
                            .look(checkbox_look())
                            .role(Role::CheckBox)
                            .aria_checked(checked == "true")
                            .aria_label(text)
                            .on_click(toggle.clone())
                            .when(is_done, |parent| {
                                parent.child(DrawnCheck::new().entrance(DrawnCheckEntrance::Draw))
                            })
                            .when(!is_done, |parent| {
                                parent.child(
                                    div().look(
                                        Look::new()
                                            .ring(theme().hairline, theme().foreground.opacity(0.3))
                                            .size(px(18.0))
                                            .rounded_full()
                                            .transition(Moves::SHADOW, 150, Curve::Default)
                                            .hover(|look| {
                                                look.ring_color(theme().foreground.opacity(0.6))
                                            }),
                                    ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_40().flex_1().flex_col())
                            .child(div().look(text_look).child(text))
                            .child(
                                Fold::new().open(is_by_assistant).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .h_6()
                                                .items_center()
                                                .gap_2()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Done by assistant")
                                        .child(
                                            html::button()
                                                .look(undo_look())
                                                .on_click(toggle)
                                                .child("Undo"),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .pl_7()
                                    .at_container(px(448.0), |look| look.pl_0()),
                            )
                            .child(
                                div()
                                    .look(pill_look())
                                    .child(OwnerMark::new(todo.owner))
                                    .child(owner_name),
                            )
                            .child(
                                div()
                                    .look(due_look)
                                    .child(CalendarIcon::new().look(Look::new().size_3()))
                                    .child(due),
                            ),
                    ),
            )
            .carried(presence)
    }
}

pub struct NotesPage {
    key: Key,
    notes: &'static [Note],
    todos: &'static [Todo],
    done_by: DoneByMap,
    is_ended: bool,
    share: MorphState,
    on_toggle_todo: EventHandler<&'static str>,
    on_share: EventHandler<()>,
}

component!(NotesPage);

#[allow(dead_code)]
impl NotesPage {
    #[track_caller]
    pub fn new(notes: &'static [Note], todos: &'static [Todo], share: MorphState) -> Self {
        Self {
            key: Key::here(),
            notes,
            todos,
            done_by: Default::default(),
            is_ended: false,
            share,
            on_toggle_todo: Callback::new(|_| {}),
            on_share: Callback::new(|_| {}),
        }
    }

    pub fn done_by(mut self, done_by: DoneByMap) -> Self {
        self.done_by = done_by;
        self
    }

    pub fn is_ended(mut self, is_ended: bool) -> Self {
        self.is_ended = is_ended;
        self
    }

    pub fn on_toggle_todo(mut self, on_toggle_todo: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_todo = Callback::new(on_toggle_todo);
        self
    }

    pub fn on_share(mut self, on_share: impl Fn(()) + 'static) -> Self {
        self.on_share = Callback::new(on_share);
        self
    }
}

impl RenderOnce for NotesPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notes,
            todos,
            done_by,
            is_ended,
            share,
            on_toggle_todo,
            on_share,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let rise_motion = rise_presence_of(should_reduce_motion());
        let mode_word = mode_word_of(is_ended);
        let has_notes = !notes.is_empty();
        let has_todos = !todos.is_empty();
        let todo_items = todo_items_of(todos, &done_by);
        let note_list = use_presence_list(window, cx, notes, key_of_note, PresenceMode::Sync);
        let todo_list = use_presence_list(window, cx, &todo_items, key_of_todo, PresenceMode::Sync);
        let note_rows = note_list.rows();
        let todo_rows = todo_list.rows();
        let actions = use_presence(window, cx, is_ended, rise_motion);
        let summary = summary_text_of(notes, todos);

        div()
            .look(page_look())
            .role(Role::Region)
            .aria_label("Notes")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(relative(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(CALL_TITLE),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .swap_key(mode_word)
                                    .content(move || mode_word),
                            ),
                    )
                    .when(actions.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().flex().items_center().gap_1p5(),
                                    actions.look(),
                                ]))
                                .child(CopyButton::new().text(summary).label("Copy the summary"))
                                .child(
                                    MorphButton::new()
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .state(share)
                                        .labels(MorphLabels::new(
                                            "Share with the team",
                                            "Sharing",
                                            "Shared",
                                        ))
                                        .on_click(move |_| on_share.call(())),
                                )
                                .carried(actions),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Notes"),
                    )
                    .when(!has_notes, |parent| {
                        parent
                            .child(EmptyLine::new().text("Notes are written here as they are said"))
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(note_rows.into_iter().map(|row| {
                                NoteRow::new(row.item, row.presence, row_motion).key(row.key)
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("To-dos"),
                    )
                    .when(!has_todos, |parent| {
                        parent.child(
                            EmptyLine::new()
                                .text("To-dos get an owner and a date when they come up"),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(todo_rows.into_iter().map(|row| {
                                TodoRow::new(row.item, row.presence, row_motion)
                                    .key(row.key)
                                    .on_toggle({
                                        let on_toggle_todo = on_toggle_todo.clone();
                                        move |event| on_toggle_todo.call(event)
                                    })
                            })),
                    ),
            )
    }
}
