use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{PlusIcon, TrashIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::textarea::Textarea;

use super::model::{Course, Note, clock_of};

fn stamp_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .h_6()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct NoteRow {
    key: Key,
    note: Note,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(note: Note, course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            note,
            course,
            player,
        }
    }
}

impl RenderOnce for NoteRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            note,
            course,
            player,
            ..
        } = self;

        let course = course;
        let id = note.id;
        let at = note.at;
        let clock = clock_of(at);
        div()
            .look(
                Look::new()
                    .group("group")
                    .flex()
                    .items_start()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_2()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
            )
            .child(
                html::button()
                    .look(stamp_look())
                    .aria_label(format!("Go to {clock}"))
                    .on_click(move |_| player.seek(at))
                    .child(clock.clone()),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().pt_0p5().text_size(px(13.0)))
                    .child(note.text.clone()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Delete the note at {clock}"))
                    .on_click(move |_| course.write().drop_note(id))
                    .child(TrashIcon::new()),
            )
    }
}

struct AddLabel {
    key: Key,
    player: MediaPlayer,
}

component!(AddLabel);

impl AddLabel {
    #[track_caller]
    pub fn new(player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            player,
        }
    }
}

impl RenderOnce for AddLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { player, .. } = self;

        let clock = clock_of(player.position());
        div()
            .look(Look::new().tabular())
            .child(format!("Add at {clock}"))
    }
}

pub struct Notes {
    key: Key,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(Notes);

#[allow(dead_code)]
impl Notes {
    #[track_caller]
    pub fn new(course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            course,
            player,
        }
    }
}

impl RenderOnce for Notes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { course, player, .. } = self;

        let course = course;
        let notes = course.read().shown_notes();
        let draft = course.read().draft.clone();
        let is_blank = draft.trim().is_empty();
        let add = {
            let course = course.clone();
            let player = player.clone();
            move |_: FormEvent| {
                prevent_default();
                let at = player.position();
                course.write().add_note(at);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(control::form(
                add,
                html::tag()
                    .look(Look::new().flex().flex_col().gap_2().px_1())
                    .on_key_down(move |_: KeyDownEvent| stop_propagation())
                    .child(
                        Textarea::new()
                            .aria_label("Your note")
                            .placeholder("What do you want to remember")
                            .rows(2)
                            .value(draft)
                            .on_value_change({
                                let course = course.clone();
                                move |text: String| course.write().draft = text
                            }),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().self_end())
                            .r#type("submit")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_blank)
                            .child(PlusIcon::new())
                            .child(AddLabel::new(player)),
                    ),
            ))
            .when(notes.is_empty(), |parent| {
                parent.child(
                    EmptyState::new()
                        .title("No note on this lesson")
                        .description("A note keeps the moment you wrote it."),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Notes of this lesson")
                    .children(notes.into_iter().map(|note| {
                        NoteRow::new(note.clone(), course, player).key(note.id.to_string())
                    })),
            )
    }
}
