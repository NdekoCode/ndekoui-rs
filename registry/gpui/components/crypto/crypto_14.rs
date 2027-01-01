use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::EyeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Illustrative, Outcome, Panel};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::StatusOrbTone;

const WORDS: [&str; 12] = [
    "harbor", "velvet", "acorn", "ladder", "quiet", "copper", "meadow", "tunnel", "window",
    "ribbon", "candle", "orbit",
];

const ASKED: [usize; 3] = [2, 6, 10];

const CHOICES: [[&str; 4]; 3] = [
    ["ladder", "acorn", "ribbon", "quiet"],
    ["tunnel", "velvet", "meadow", "candle"],
    ["candle", "orbit", "window", "copper"],
];

fn word_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(2)
        .gap_1p5()
        .transition(Moves::MOVE, 200, Curve::Default)
        .sm(|look| look.grid_cols(3))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Write,
    Check,
    Done,
}

type Answers = [Option<&'static str>; 3];

fn is_right(answers: Answers, place: usize) -> bool {
    let wanted = WORDS[ASKED[place]];
    answers[place] == Some(wanted)
}

fn are_all_right(answers: Answers) -> bool {
    (0..ASKED.len()).all(|place| is_right(answers, place))
}

fn are_all_given(answers: Answers) -> bool {
    answers.iter().all(Option::is_some)
}

fn answered(answers: Answers, place: usize, word: &'static str) -> Answers {
    let mut next = answers;
    next[place] = Some(word);
    next
}

/// The ink of a word nobody can read yet.
fn secret_ink_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new();
    }
    Look::new().relative().text_color(transparent_black())
}

/// What is seen of a hidden word: a soft smudge of the same width.
fn smudge() -> impl IntoElement {
    let ink = theme().foreground.opacity(0.3);
    let look = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_1()
        .bottom_1()
        .rounded_full()
        .bg(ink)
        .blur(px(5.0));
    div().look(look)
}

fn step_words_of(step: Step) -> &'static str {
    match step {
        Step::Write => "Step 1 of 2. Write the words on paper, in this order.",
        Step::Check => "Step 2 of 2. Pick the words you wrote down.",
        Step::Done => "Your backup is checked.",
    }
}

fn choice_variant_of(is_picked: bool) -> ButtonVariant {
    if is_picked {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn question_of(place: usize) -> String {
    let position = ASKED[place] + 1;
    format!("Word number {position}")
}

struct Question {
    key: Key,
    place: usize,
    answers: Answers,
    on_answer: EventHandler<&'static str>,
}

component!(Question);

impl Question {
    #[track_caller]
    pub fn new(answers: Answers) -> Self {
        Self {
            key: Key::here(),
            place: 0,
            answers,
            on_answer: Callback::new(|_| {}),
        }
    }

    pub fn place(mut self, place: usize) -> Self {
        self.place = place;
        self
    }

    pub fn on_answer(mut self, on_answer: impl Fn(&'static str) + 'static) -> Self {
        self.on_answer = Callback::new(on_answer);
        self
    }
}

impl RenderOnce for Question {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            place,
            answers,
            on_answer,
            ..
        } = self;

        let label = question_of(place);
        let picked = answers[place];
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::Group)
            .aria_label(label.clone())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_1p5()
                            .sm(|look| look.grid_cols(4)),
                    )
                    .children(CHOICES[place].into_iter().map(|word| {
                        Button::new()
                            .key(word)
                            .variant(choice_variant_of(picked == Some(word)))
                            .aria_pressed(picked == Some(word))
                            .on_click({
                                let on_answer = on_answer.clone();
                                let word = word;
                                move |_| on_answer.call(word)
                            })
                            .child(word)
                    })),
            )
    }
}

pub struct Crypto14 {
    key: Key,
}

component!(Crypto14);
ndekoui_gpui::default_new!(Crypto14);

#[allow(dead_code)]
impl Crypto14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Write);
        let is_shown = use_signal(window, cx, || false);
        let has_written = use_signal(window, cx, || false);
        let answers = use_signal(window, cx, Answers::default);
        let has_error = use_signal(window, cx, || false);
        let check_id = use_id(window, cx);

        let verify = {
            let answers = answers.clone();
            let has_error = has_error.clone();
            let is_shown = is_shown.clone();
            let step = step.clone();
            move |_| {
                if are_all_right(answers()) {
                    is_shown.set(false);
                    step.set(Step::Done);
                    return;
                }
                has_error.set(true);
            }
        };
        let go_back = {
            let answers = answers.clone();
            let has_error = has_error.clone();
            let is_shown = is_shown.clone();
            let step = step.clone();
            move || {
                answers.set(Answers::default());
                has_error.set(false);
                is_shown.set(false);
                step.set(Step::Write);
            }
        };

        Panel::new()
            .title("Recovery phrase")
            .hint(step_words_of(step()))
            .child(
                match step() {
                    Step::Write => {
                        Roots::new()
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .child(
                                        div()
                                            .look(word_grid_look())
                                            .role(Role::List)
                                            .data("aria-hidden", !is_shown())
                                            .children(
                                                WORDS
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(index, word)| {
                                                        div()
                                                            .id(word)
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme().foreground.opacity(0.04))
                                                                    .flex()
                                                                    .items_baseline()
                                                                    .gap_2()
                                                                    .rounded(theme().radius_md)
                                                                    .px_2p5()
                                                                    .py_1p5()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(cn([
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .w_4()
                                                                            .text_right()
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                        secret_ink_of(is_shown()),
                                                                    ]))
                                                                    .child((index + 1).to_string())
.when(!is_shown(), |number| number.child(smudge())),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(cn([
                                                                        Look::new().font_family(MONO),
                                                                        secret_ink_of(is_shown()),
                                                                    ]))
                                                                    .child(word)
.when(!is_shown(), |text| text.child(smudge())),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .when(
                                        !is_shown(),
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .absolute()
                                                                .inset_0()
                                                                .flex()
                                                                .items_center()
                                                                .justify_center(),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click({
                                                                    let is_shown = is_shown.clone();
                                                                    move |_| is_shown.set(true)
                                                                })
                                                                .child(EyeIcon::new())
                                                                .child("Show the words"),
                                                        ),
                                                )
                                        },
                                    ),
                            )
                            .child(
                                Callout::new()
                                    .tone(CalloutTone::Warning)
                                    .child(
                                        "Anyone with these words can take everything. No support team will ever ask for them. Avoid photos and copies in the cloud.",
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(
                                        Checkbox::new()
                                            .id(check_id.clone())
                                            .checked(has_written())
                                            .disabled(!is_shown() && !has_written())
                                            .on_checked_change({
                                                let has_written = has_written.clone();
                                                move |next: bool| has_written.set(next)
                                            }),
                                    )
                                    .child(
                                        Label::new()
                                            .look(Look::new().font_weight(FontWeight::NORMAL))
                                            .r#for(check_id)
                                            .child("I wrote the 12 words on paper"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .size(ButtonSize::Lg)
                                    .disabled(!has_written())
                                    .on_click(move |_| step.set(Step::Check))
                                    .child("Check my backup"),
                            )
                            .into_any_element()
                    }
                    Step::Check => {
                        Roots::new()
                            .children(
                                (0..ASKED.len())
                                    .map(|place| {
                                        Question::new(answers())
                                            .key(place)
                                            .place(place)
                                            .on_answer({
                                                let answers = answers.clone();
                                                let has_error = has_error.clone();
                                                move |word: &'static str| {
                                                    let next = answered(answers(), place, word);
                                                    answers.set(next);
                                                    has_error.set(false);
                                                }
                                            })
                                    }),
                            )
                            .child(
                                Fold::new()
                                    .open(has_error())
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .role(Role::Alert)
                                            .child(
                                                Callout::new()
                                                    .tone(CalloutTone::Danger)
                                                    .child(
                                                        "At least one word is wrong. Look at your paper again, or go back to the words.",
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_2())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Lg)
                                            .on_click(move |_| go_back())
                                            .child("See the words again"),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().flex_1())
                                            .size(ButtonSize::Lg)
                                            .disabled(!are_all_given(answers()))
                                            .on_click(verify)
                                            .child("Confirm"),
                                    ),
                            )
                            .into_any_element()
                    }
                    Step::Done => {
                        Outcome::new(StatusOrbTone::Success)
                            .title("Your wallet can be recovered")
                            .text(
                                "Keep the paper somewhere dry and private. A second copy in another place helps.",
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| go_back())
                                    .child("Review the phrase"),
                            )
                            .into_any_element()
                    }
                },
            )
            .child(
                Illustrative::new()
                    .text("Example words, never use them for a real wallet"),
            )
    }
}
