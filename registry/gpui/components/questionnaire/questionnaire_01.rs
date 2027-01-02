use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowLeftIcon, CheckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::{
    bar_fill_look, bar_look, bar_style_of, card_look, choice_look, step_look,
};

struct Question {
    title: &'static str,
    choices: &'static [&'static str],
}

const QUESTIONS: [Question; 4] = [
    Question {
        title: "How do you usually buy your bread?",
        choices: &[
            "At the counter",
            "By delivery",
            "At the market",
            "I bake my own",
        ],
    },
    Question {
        title: "Which loaf goes first at your table?",
        choices: &["Rye", "Spelt", "Poppy rolls", "Whatever is warm"],
    },
    Question {
        title: "When would you like it to arrive?",
        choices: &[
            "Before seven",
            "Before nine",
            "Around noon",
            "In the evening",
        ],
    },
    Question {
        title: "What would make you order more often?",
        choices: &[
            "Smaller loaves",
            "A weekly plan",
            "More cakes",
            "Nothing, it is fine",
        ],
    },
];

const MOVE_ON_MS: u64 = 380;

const LETTERS: [&str; 4] = ["A", "B", "C", "D"];

fn letter_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(Clone, Debug, PartialEq)]
struct Survey {
    place: usize,
    answers: [Option<usize>; QUESTIONS.len()],
    is_moving: bool,
}

impl Survey {
    fn new() -> Self {
        Self {
            place: 0,
            answers: [None; QUESTIONS.len()],
            is_moving: false,
        }
    }

    fn is_finished(&self) -> bool {
        self.place == QUESTIONS.len()
    }

    fn shown_place(&self) -> Option<usize> {
        (!self.is_finished()).then_some(self.place)
    }

    fn answer(&self) -> Option<usize> {
        self.answers.get(self.place).copied().flatten()
    }

    fn choose(&mut self, choice: usize) {
        if self.is_finished() {
            return;
        }
        self.answers[self.place] = Some(choice);
        self.is_moving = true;
    }

    fn go_on(&mut self) {
        self.is_moving = false;
        if self.is_finished() {
            return;
        }
        self.place += 1;
    }

    fn go_back(&mut self) {
        self.is_moving = false;
        self.place = self.place.saturating_sub(1);
    }

    fn step_choice(&mut self, is_back: bool) {
        if self.is_finished() {
            return;
        }
        let count = QUESTIONS[self.place].choices.len();
        let next = match (self.answer(), is_back) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(choice), false) => (choice + 1) % count,
            (Some(choice), true) => (choice + count - 1) % count,
        };
        self.answers[self.place] = Some(next);
    }

    fn press(&mut self, key: &str) -> bool {
        if self.is_finished() {
            return false;
        }
        let letter = key.to_uppercase();
        let choice = LETTERS.iter().position(|known| *known == letter);
        if let Some(choice) = choice {
            self.choose(choice);
            return true;
        }
        match key {
            "ArrowDown" => self.step_choice(false),
            "ArrowUp" => self.step_choice(true),
            "Enter" if self.answer().is_some() => self.go_on(),
            _ => return false,
        }
        true
    }

    fn place_text(&self) -> String {
        if self.is_finished() {
            return "Done".to_string();
        }
        format!("{} of {}", self.place + 1, QUESTIONS.len())
    }
}

struct Step {
    key: Key,
    place: usize,
    survey: Signal<Survey>,
}

component!(Step);

impl Step {
    #[track_caller]
    pub fn new(survey: Signal<Survey>) -> Self {
        Self {
            key: Key::here(),
            place: 0,
            survey,
        }
    }

    pub fn place(mut self, place: usize) -> Self {
        self.place = place;
        self
    }
}

impl RenderOnce for Step {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { place, survey, .. } = self;

        div()
            .look(step_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_xl()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child(QUESTIONS[place].title),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::RadioGroup)
                    .aria_label(QUESTIONS[place].title)
                    .children((0..QUESTIONS[place].choices.len()).map(|choice| {
                        html::button()
                            .key(choice)
                            .look(choice_look())
                            .role(Role::RadioButton)
                            .aria_checked(survey.read().answers[place] == Some(choice))
                            .on_click({
                                let choice = choice.clone();
                                let survey = survey.clone();
                                move |_| survey.write().choose(choice)
                            })
                            .child(
                                div()
                                    .look(letter_look())
                                    .data("aria-hidden", true)
                                    .child(LETTERS[choice]),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex_1())
                                    .child(QUESTIONS[place].choices[choice]),
                            )
                            .when(survey.read().answers[place] == Some(choice), |parent| {
                                parent.child(
                                    CheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .size_4()
                                            .transition(
                                                Moves::OPACITY | Moves::MOVE,
                                                150,
                                                Curve::Default,
                                            )
                                            .starting(|look| look.scale(0.5).opacity(0.0)),
                                    ),
                                )
                            })
                    })),
            )
    }
}

pub struct Questionnaire01 {
    key: Key,
}

component!(Questionnaire01);
ndekoui_gpui::default_new!(Questionnaire01);

#[allow(dead_code)]
impl Questionnaire01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let survey = use_signal(window, cx, Survey::new);
        let id = use_id(window, cx);
        let frame_id = use_signal(window, cx, || id);
        use_cleanup_effect(window, cx, {
            let frame_id = frame_id.clone();
            let survey = survey.clone();
            move || {
                if !survey.read().is_moving {
                    return;
                }
                let finish = {
                    let frame_id = frame_id.clone();
                    let survey = survey.clone();
                    move || {
                        survey.write().go_on();
                        focus_on(&frame_id.peek());
                    }
                };
                let timer = start_timeout(finish, MOVE_ON_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let press_key = {
            let survey = survey.clone();
            move |event: KeyDownEvent| {
                let has_modifier =
                    event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                if has_modifier {
                    return;
                }
                let is_handled = survey.write().press(&html::key_of(&event).to_string());
                if is_handled {
                    prevent_default();
                }
            }
        };
        let go_back = {
            let frame_id = frame_id.clone();
            let survey = survey.clone();
            move |_: ClickEvent| {
                survey.write().go_back();
                focus_on(&frame_id.peek());
            }
        };
        let start_again = {
            let frame_id = frame_id.clone();
            let survey = survey.clone();
            move |_: ClickEvent| {
                survey.set(Survey::new());
                focus_on(&frame_id.peek());
            }
        };
        let keep_enter = move |event: KeyDownEvent| {
            if html::key_of(&event) == WebKey::Enter {
                stop_propagation();
            }
        };
        html::tag()
            .look(
                cn([
                    card_look(),
                    Look::new()
                        .min_h(rems(25.0))
                        .max_w(rems(28.0))
                        .gap_6()
                        .p_6()
                        .focus_visible(|look| {
                            look.ring(px(3.0), theme().ring.opacity(0.5))
                        }),
                ]),
            )
            .role(Role::Region)
            .id(frame_id.peek().clone())
            .tabindex(0)
            .aria_label("Four questions about bread")
            .on_key_down(press_key)
            .child(
                html::tag()
                    .look(Look::new().flex().items_center().gap_3())
                    .on_key_down(keep_enter)
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Previous question")
                            .disabled(survey.read().place == 0)
                            .on_click(go_back)
                            .child(ArrowLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(bar_look())
                            .child(
                                div()
                                    .look(
                                        cn([
                                            bar_fill_look(),
                                            bar_style_of(survey.read().place, QUESTIONS.len()),
                                        ]),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(survey.read().place_text()),
                    ),
            )
            .map(|parent| {
                if survey.read().is_finished() {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_3()
                                        .text_center()
                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().success.opacity(0.1))
                                                .text_color(theme().success_foreground)
                                                .flex()
                                                .size_11()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full(),
                                        )
                                        .child(CheckIcon::new().look(Look::new().size_5())),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_xl()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child("Thank you"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .max_w_64()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "Ines reads every answer on Sunday evening, when the ovens are off.",
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click(start_again)
                                        .child("Answer again"),
                                ),
                        );
                }
                parent
                    .children(
                        survey
                            .read()
                            .shown_place()
                            .into_iter()
                            .map(|place| Step::new(survey).key(place).place(place)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_auto()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(Kbd::new().child("A"))
                            .child("to")
                            .child(Kbd::new().child("D"))
                            .child("to answer"),
                    )
            })
    }
}
