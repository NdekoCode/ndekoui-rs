use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, CheckIcon, ChevronRightIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::looks::{card_look, choice_look, step_look};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Kind,
    Guests,
    Allergies,
    Pickup,
    Address,
    Result,
}

#[derive(Clone)]
struct Choice {
    text: &'static str,
    next: Step,
}

const fn choice(text: &'static str, next: Step) -> Choice {
    Choice { text, next }
}

const KIND_CHOICES: [Choice; 3] = [
    choice("A birthday", Step::Guests),
    choice("A meeting at work", Step::Pickup),
    choice("Just for me", Step::Allergies),
];

const GUEST_CHOICES: [Choice; 3] = [
    choice("Up to eight", Step::Allergies),
    choice("Up to twenty", Step::Allergies),
    choice("More than twenty", Step::Pickup),
];

const ALLERGY_CHOICES: [Choice; 3] = [
    choice("Nuts", Step::Pickup),
    choice("Sesame", Step::Pickup),
    choice("None that I know of", Step::Pickup),
];

const PICKUP_CHOICES: [Choice; 2] = [
    choice("I will come to the shop", Step::Result),
    choice("Bring it to me", Step::Address),
];

const ADDRESS_CHOICES: [Choice; 3] = [
    choice("On the coast road", Step::Result),
    choice("Up the hill", Step::Result),
    choice("Somewhere else", Step::Result),
];

impl Step {
    fn title(self) -> &'static str {
        match self {
            Step::Kind => "What is the cake for?",
            Step::Guests => "How many people will share it?",
            Step::Allergies => "Is there something to leave out?",
            Step::Pickup => "How does it get to you?",
            Step::Address => "Where do you live?",
            Step::Result => "Here is what we suggest",
        }
    }

    fn choices(self) -> &'static [Choice] {
        match self {
            Step::Kind => &KIND_CHOICES,
            Step::Guests => &GUEST_CHOICES,
            Step::Allergies => &ALLERGY_CHOICES,
            Step::Pickup => &PICKUP_CHOICES,
            Step::Address => &ADDRESS_CHOICES,
            Step::Result => &[],
        }
    }

    fn short(self) -> &'static str {
        match self {
            Step::Kind => "For",
            Step::Guests => "Guests",
            Step::Allergies => "Without",
            Step::Pickup => "Delivery",
            Step::Address => "Address",
            Step::Result => "Result",
        }
    }
}

fn path_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_md)
        .p_1p5()
        .text_left()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            200,
            Curve::Default,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

#[derive(Clone, Debug, PartialEq)]
struct Trail {
    past: Vec<(Step, usize)>,
    step: Step,
}

impl Trail {
    fn new() -> Self {
        Self {
            past: Vec::new(),
            step: Step::Kind,
        }
    }

    fn choose(&mut self, index: usize) {
        let next = self.step.choices()[index].next;
        self.past.push((self.step, index));
        self.step = next;
    }

    fn return_to(&mut self, step: Step) {
        let place = self.past.iter().position(|(past, _)| *past == step);
        if let Some(place) = place {
            self.past.truncate(place);
            self.step = step;
        }
    }

    fn go_back(&mut self) {
        if let Some((step, _)) = self.past.pop() {
            self.step = step;
        }
    }

    fn answer_to(&self, step: Step) -> Option<usize> {
        let mut past = self.past.iter();
        let found = past.find(|(asked, _)| *asked == step);
        found.map(|(_, index)| *index)
    }

    fn cake(&self) -> &'static str {
        let is_big = self.answer_to(Step::Guests) == Some(2);
        let is_work = self.answer_to(Step::Kind) == Some(1);
        let is_small = self.answer_to(Step::Kind) == Some(2);
        if is_big || is_work {
            return "Two trays of plum cake, already cut";
        }
        if self.answer_to(Step::Allergies) == Some(0) {
            return "The honey cake, made without nuts";
        }
        if is_small {
            return "One slice of each cake in a box";
        }
        "The honey cake, whole, with candles"
    }

    fn delivery(&self) -> &'static str {
        if self.answer_to(Step::Pickup) == Some(0) {
            return "Ready at the counter from eight.";
        }
        match self.answer_to(Step::Address) {
            Some(0) => "The van passes before nine.",
            Some(1) => "The van passes before eleven.",
            _ => "We call you to agree on a place.",
        }
    }
}

fn answer_text_of(step: Step, index: usize) -> &'static str {
    step.choices()[index].text
}

pub struct Questionnaire05 {
    key: Key,
}

component!(Questionnaire05);
ndekoui_gpui::default_new!(Questionnaire05);

#[allow(dead_code)]
impl Questionnaire05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let trail = use_signal(window, cx, Trail::new);
        div()
            .look(
                cn([
                    card_look(),
                    Look::new()
                        .min_h(rems(22.0))
                        .max_w(rems(42.0))
                        .sm(|look| look.flex_row()),
                ]),
            )
            .role(Role::Region)
            .aria_label("Find a cake")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_4().p_5())
                    .children(
                        [trail.read().step]
                            .into_iter()
                            .map(|step| {
                                div()
                                    .id(format!("{step:?}"))
                                    .look(step_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(step.title()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .children(
                                                (0..step.choices().len())
                                                    .map(|index| {
                                                        html::button()
                                                            .key(index)
                                                            .look(choice_look())
                                                            .on_click({
                                                                let index = index.clone();
                                                                let trail = trail.clone();
                                                                move |_| trail.write().choose(index)
                                                            })
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex_1())
                                                                    .child(step.choices()[index].text),
                                                            )
                                                            .child(
                                                                ChevronRightIcon::new()
                                                                    .look(
                                                                        Look::new().text_color(theme().muted_foreground).size_4(),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .when(
                                        step == Step::Result,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .bg(theme().primary.opacity(0.08))
                                                                .flex()
                                                                .flex_col()
                                                                .gap_1()
                                                                .rounded(theme().radius_lg)
                                                                .p_4(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(FontWeight::SEMIBOLD),
                                                                )
                                                                .child(trail.read().cake()),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .text_size(px(13.0)),
                                                                )
                                                                .child(trail.read().delivery()),
                                                        ),
                                                )
                                                .child(
                                                    Button::new()
                                                        .look(Look::new().w_fit())
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click({
                                                            let trail = trail.clone();
                                                            move |_| trail.set(Trail::new())
                                                        })
                                                        .child(RotateCcwIcon::new())
                                                        .child("Start over"),
                                                )
                                        },
                                    )
                            }),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().mt_auto().ml_neg_2().w_fit())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(trail.read().past.is_empty())
                            .on_click({
                                let trail = trail.clone();
                                move |_| trail.write().go_back()
                            })
                            .child(ArrowLeftIcon::new())
                            .child("Back"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_4()
                            .sm(|look| {
                                look.hairline_l().w_56().flex_shrink_0().border_t_0()
                            }),
                    )
                    .role(Role::Complementary)
                    .aria_label("Your answers")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .px_1p5()
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Your answers"),
                    )
                    .children(
                        trail
                            .read()
                            .past
                            .clone()
                            .into_iter()
                            .map(|past| {
                                html::button()
                                    .key(format!("{:?}", past.0))
                                    .look(path_row_look())
                                    .title("Change this answer")
                                    .on_click({
                                        let past = past.clone();
                                        let trail = trail.clone();
                                        move |_| trail.write().return_to(past.0)
                                    })
                                    .child(
                                        CheckIcon::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .mt_0p5()
                                                    .size_3p5()
                                                    .flex_shrink_0(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(past.0.short()),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().text_size(px(13.0)))
                                                    .child(answer_text_of(past.0, past.1)),
                                            ),
                                    )
                            }),
                    )
                    .when(
                        trail.read().past.is_empty(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_1p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            "They will line up here. Press one to change it, the next questions may differ.",
                                        ),
                                )
                        },
                    ),
            )
    }
}
