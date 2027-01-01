use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{Carousel, CarouselContent, CarouselDots, CarouselItem};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .h_10()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .px_3()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Question {
    text: &'static str,
    short: &'static str,
    choices: [&'static str; 3],
}

const QUESTIONS: [Question; 3] = [
    Question {
        text: "What brings you to the library most often?",
        short: "Comes for",
        choices: ["Books to take home", "A quiet table", "The evening talks"],
    },
    Question {
        text: "When would you like us to open longer?",
        short: "Longer on",
        choices: ["Weekday evenings", "Sunday mornings", "It is fine as it is"],
    },
    Question {
        text: "How should we tell you about new books?",
        short: "Told by",
        choices: ["A letter each month", "A shelf by the door", "No need to"],
    },
];

fn answered_text_of(answers: &[Option<usize>]) -> String {
    let count = answers.iter().flatten().count();
    let whole = QUESTIONS.len();
    format!("{count} of {whole} answered")
}

fn answer_of(question: Question, answer: Option<usize>) -> &'static str {
    let Some(answer) = answer else {
        return "Skipped";
    };
    question.choices[answer]
}

fn next_label_of(has_answer: bool) -> &'static str {
    if has_answer {
        return "Next question";
    }
    "Skip this question"
}

pub struct Carousel04 {
    key: Key,
}

component!(Carousel04);
ndekoui_gpui::default_new!(Carousel04);

#[allow(dead_code)]
impl Carousel04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Carousel04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || 0_usize);
        let answers = use_signal(window, cx, || vec![None::<usize>; QUESTIONS.len()]);
        let is_end = index() == QUESTIONS.len();
        let has_answer = answers.read().get(index()).copied().flatten().is_some();
        let restart = {
            let answers = answers.clone();
            let index = index.clone();
            move |_: ClickEvent| {
                answers.set(vec![None; QUESTIONS.len()]);
                index.set(0);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Library survey")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Three short questions"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(answered_text_of(&answers.read())),
                    ),
            )
            .child(
                Carousel::new()
                    .aria_label("Questions")
                    .index(index())
                    .on_index_change({
                        let index = index.clone();
                        move |next: usize| index.set(next)
                    })
                    .child(
                        CarouselContent::new()
                            .children(QUESTIONS.into_iter().enumerate().map(
                                |(position, question)| {
                                    CarouselItem::new()
                                        .key(question.short)
                                        .look(Look::new().flex().flex_col().gap_2().p_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .mb_1()
                                                        .min_h_10()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .balance(),
                                                )
                                                .child(question.text),
                                        )
                                        .children(question.choices.into_iter().enumerate().map(
                                            |(choice, text)| {
                                                html::button()
                                                    .key(text)
                                                    .look(choice_look())
                                                    .aria_pressed(
                                                        answers.read()[position] == Some(choice),
                                                    )
                                                    .on_click({
                                                        let answers = answers.clone();
                                                        let index = index.clone();
                                                        let position = position.clone();
                                                        move |_| {
                                                            answers.write()[position] =
                                                                Some(choice);
                                                            index.set(position + 1);
                                                        }
                                                    })
                                                    .child(text)
                                            },
                                        ))
                                },
                            ))
                            .child(
                                CarouselItem::new()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_3()
                                            .p_1()
                                            .text_center(),
                                    )
                                    .when(is_end, |parent| {
                                        parent.child(
                                            DrawnCheck::new()
                                                .look(Look::new().size_8())
                                                .tone(DrawnCheckTone::Success),
                                        )
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Thank you, here is what we noted"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .grid()
                                                    .w_full()
                                                    .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                                                    .gap_x_4()
                                                    .gap_y_1()
                                                    .text_left()
                                                    .text_size(px(13.0)),
                                            )
                                            .children(QUESTIONS.into_iter().enumerate().flat_map(
                                                |(position, question)| {
                                                    Roots::new()
                                                        .child(
                                                            div()
                                                                .id(question.short)
                                                                .look(Look::new().text_color(
                                                                    theme().muted_foreground,
                                                                ))
                                                                .child(question.short),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().truncate())
                                                                .child(answer_of(
                                                                    question,
                                                                    answers.read()[position],
                                                                )),
                                                        )
                                                },
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .on_click(restart)
                                            .child("Answer again"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_9()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .pt_2(),
                            )
                            .child(CarouselDots::new())
                            .when(!is_end, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| *index.write() += 1)
                                        .child(next_label_of(has_answer)),
                                )
                            }),
                    ),
            )
    }
}
