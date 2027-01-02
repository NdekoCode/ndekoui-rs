use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::lessons::open_lesson;
use super::model::{Course, QUESTIONS, Question, result_of};

fn choice_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn choice_look_of(is_picked: bool, is_right: bool, is_checked: bool) -> Look {
    if is_checked && is_right {
        return Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground);
    }
    if is_checked && is_picked {
        return Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink);
    }
    if is_picked {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

struct ChoiceRow {
    key: Key,
    label: &'static str,
    is_picked: bool,
    is_right: bool,
    is_checked: bool,
}

component!(ChoiceRow);

impl ChoiceRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            is_picked: false,
            is_right: false,
            is_checked: false,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_right(mut self, is_right: bool) -> Self {
        self.is_right = is_right;
        self
    }

    pub fn is_checked(mut self, is_checked: bool) -> Self {
        self.is_checked = is_checked;
        self
    }
}

impl RenderOnce for ChoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            is_picked,
            is_right,
            is_checked,
            ..
        } = self;

        let is_wrong_pick = is_checked && is_picked && !is_right;
        let is_answer = is_checked && is_right;
        html::label()
            .look(cn([
                choice_look(),
                choice_look_of(is_picked, is_right, is_checked),
            ]))
            .child(RadioGroupItem::new().value(label).aria_label(label))
            .child(div().look(Look::new().min_w_0().flex_1()).child(label))
            .when(is_answer, |parent| {
                parent.child(CheckIcon::new().look(Look::new().size_4().flex_shrink_0()))
            })
            .when(is_wrong_pick, |parent| {
                parent.child(XIcon::new().look(Look::new().size_4().flex_shrink_0()))
            })
    }
}

struct QuestionCard {
    key: Key,
    place: usize,
    question: Question,
    course: Signal<Course>,
}

component!(QuestionCard);

impl QuestionCard {
    #[track_caller]
    pub fn new(question: Question, course: Signal<Course>) -> Self {
        Self {
            key: Key::here(),
            place: 0,
            question,
            course,
        }
    }

    pub fn place(mut self, place: usize) -> Self {
        self.place = place;
        self
    }
}

impl RenderOnce for QuestionCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            place,
            question,
            course,
            ..
        } = self;

        let course = course;
        let answer = course.read().answer_of(place);
        let is_checked = course.read().is_checked();
        let value = answer.map_or("", |choice| question.choices[choice]);
        div()
            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(question.text),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().gap_1p5())
                    .value(value)
                    .disabled(is_checked)
                    .aria_label(question.text)
                    .on_value_change(move |label: String| course.write().answer(place, &label))
                    .children(
                        question
                            .choices
                            .into_iter()
                            .enumerate()
                            .map(|(index, label)| {
                                ChoiceRow::new()
                                    .key(label)
                                    .label(label)
                                    .is_picked(answer == Some(index))
                                    .is_right(question.right == index)
                                    .is_checked(is_checked)
                            }),
                    ),
            )
            .when(is_checked, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(question.why),
                )
            })
    }
}

pub struct Quiz {
    key: Key,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(Quiz);

#[allow(dead_code)]
impl Quiz {
    #[track_caller]
    pub fn new(course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            course,
            player,
        }
    }
}

impl RenderOnce for Quiz {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { course, player, .. } = self;

        let course = course;
        let current = course.read().current;
        let questions = course.read().lesson().questions;
        let is_checked = course.read().is_checked();
        let can_check = course.read().can_check();
        let score = course.read().score();
        let next = course.read().next();
        let has_passed = score == QUESTIONS;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Quiz")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Quiz, 2 questions"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_5()
                            .at_container(px(896.0), |look| look.flex_row()),
                    )
                    .children(questions.into_iter().enumerate().map(|(place, question)| {
                        QuestionCard::new(question, course)
                            .key(format!("{current}-{place}"))
                            .place(place)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .map(|parent| {
                        if !is_checked {
                            return parent.child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .disabled(!can_check)
                                    .on_click(move |_| course.write().check())
                                    .child("Check my answers"),
                            );
                        }
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mr_auto()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(result_of(score)),
                            )
                            .when(!has_passed, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click({
                                            let course = course.clone();
                                            move |_| course.write().retry()
                                        })
                                        .child(RotateCcwIcon::new())
                                        .child("Try again"),
                                )
                            })
                            .when_some(next.filter(|_| has_passed), |parent, lesson| {
                                parent.child(
                                    Button::new()
                                        .on_click(move |_| open_lesson(course, player, lesson))
                                        .child("Next lesson")
                                        .child(ArrowRightIcon::new()),
                                )
                            })
                    }),
            )
    }
}
