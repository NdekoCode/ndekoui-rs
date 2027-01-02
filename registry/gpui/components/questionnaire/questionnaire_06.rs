use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::PencilIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::spinner::Spinner;

use super::parts::looks::card_look;

#[derive(Clone)]
struct Entry {
    question: &'static str,
    is_needed: bool,
}

const ENTRIES: [Entry; 5] = [
    Entry {
        question: "Name on the order",
        is_needed: true,
    },
    Entry {
        question: "Phone number",
        is_needed: true,
    },
    Entry {
        question: "Which loaves, and how many",
        is_needed: true,
    },
    Entry {
        question: "Day of delivery",
        is_needed: true,
    },
    Entry {
        question: "A word for the driver",
        is_needed: false,
    },
];

const SEND_MS: u64 = 1100;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Review,
    Sending,
    Sent,
}

#[derive(Clone, Debug, PartialEq)]
struct Review {
    answers: Vec<String>,
    editing: Option<usize>,
    draft: String,
    stage: Stage,
    has_agreed: bool,
}

impl Review {
    fn new() -> Self {
        let answers = [
            "Tove Lindahl",
            "",
            "2 rye, 12 poppy rolls",
            "Friday before nine",
            "",
        ];
        Self {
            answers: answers.map(str::to_string).to_vec(),
            editing: None,
            draft: String::new(),
            stage: Stage::Review,
            has_agreed: false,
        }
    }

    fn edit(&mut self, index: usize) {
        self.draft = self.answers[index].clone();
        self.editing = Some(index);
    }

    fn keep(&mut self) {
        if let Some(index) = self.editing.take() {
            self.answers[index] = self.draft.trim().to_string();
        }
    }

    fn cancel(&mut self) {
        self.editing = None;
    }

    fn is_missing(&self, index: usize) -> bool {
        ENTRIES[index].is_needed && self.answers[index].is_empty()
    }

    fn missing_count(&self) -> usize {
        let indexes = 0..ENTRIES.len();
        indexes.filter(|index| self.is_missing(*index)).count()
    }

    fn can_send(&self) -> bool {
        let is_whole = self.missing_count() == 0 && self.editing.is_none();
        let can_leave = self.has_agreed && self.stage == Stage::Review;
        is_whole && can_leave
    }

    fn shown_answer(&self, index: usize) -> String {
        let answer = self.answers[index].clone();
        if !answer.is_empty() {
            return answer;
        }
        if self.is_missing(index) {
            return "Missing".to_string();
        }
        "Nothing written".to_string()
    }

    fn answer_look(&self, index: usize) -> Look {
        if self.is_missing(index) {
            return Look::new().text_color(theme().destructive_ink);
        }
        if self.answers[index].is_empty() {
            return Look::new().text_color(theme().muted_foreground);
        }
        Look::new()
    }

    fn message(&self) -> String {
        match (self.stage, self.missing_count()) {
            (Stage::Sent, _) => "The order is in. We bake it on Thursday night.".to_string(),
            (_, 0) => "Everything is filled in".to_string(),
            (_, count) => format!("{} still missing", count_of(count, "answer", None)),
        }
    }
}

fn edit_label_of(index: usize) -> String {
    format!("Edit: {}", ENTRIES[index].question)
}

fn field_id_of(base: &str, index: usize) -> String {
    format!("{base}-field-{index}")
}

fn button_id_of(base: &str, index: usize) -> String {
    format!("{base}-edit-{index}")
}

struct EntryRow {
    key: Key,
    index: usize,
    base: Signal<String>,
    review: Signal<Review>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(base: Signal<String>, review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            base,
            review,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for EntryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            base,
            review,
            ..
        } = self;

        let start = {
            let base = base.clone();
            let index = index.clone();
            let review = review.clone();
            move |_: ClickEvent| {
                review.write().edit(index);
                focus_on(&field_id_of(&base.peek(), index));
            }
        };
        let submit = {
            let base = base.clone();
            let index = index.clone();
            let review = review.clone();
            move |_: FormEvent| {
                prevent_default();
                review.write().keep();
                focus_on(&button_id_of(&base.peek(), index));
            }
        };
        let press_key = {
            let base = base.clone();
            let index = index.clone();
            let review = review.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() == "Escape" {
                    stop_propagation();
                    review.write().cancel();
                    focus_on(&button_id_of(&base.peek(), index));
                }
            }
        };
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .min_h(rems(3.75))
                    .flex_col()
                    .justify_center()
                    .px_4()
                    .py_2p5()
                    .last(|look| look.border_b_0()),
            )
            .map(|parent| {
                if review.read().editing == Some(index) {
                    return parent.child(control::form(
                        submit,
                        html::tag()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .on_key_down(press_key)
                            .child(
                                Label::new()
                                    .r#for(field_id_of(&base.peek(), index))
                                    .child(ENTRIES[index].question),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_1p5())
                                    .child(
                                        div().look(Look::new().min_w_0().flex_1()).child(
                                            Input::new()
                                                .id(field_id_of(&base.peek(), index))
                                                .value(review.read().draft.clone())
                                                .on_value_change(move |next: String| {
                                                    review.write().draft = next;
                                                }),
                                        ),
                                    )
                                    .child(Button::new().r#type("submit").child("Keep")),
                            ),
                    ));
                }
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_3())
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(ENTRIES[index].question),
                                )
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().text_size(px(13.0)),
                                            review.read().answer_look(index),
                                        ]))
                                        .child(review.read().shown_answer(index)),
                                ),
                        )
                        .when(review.read().stage == Stage::Review, |parent| {
                            parent.child(
                                Button::new()
                                    .id(button_id_of(&base.peek(), index))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(edit_label_of(index))
                                    .on_click(start)
                                    .child(PencilIcon::new()),
                            )
                        }),
                )
            })
    }
}

pub struct Questionnaire06 {
    key: Key,
}

component!(Questionnaire06);
ndekoui_gpui::default_new!(Questionnaire06);

#[allow(dead_code)]
impl Questionnaire06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let review = use_signal(window, cx, Review::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        use_cleanup_effect(window, cx, {
            let review = review.clone();
            move || {
                if review.read().stage != Stage::Sending {
                    return;
                }
                let timer = start_timeout(
                    {
                        let review = review.clone();
                        move || review.write().stage = Stage::Sent
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        div()
            .look(cn([card_look(), Look::new().max_w(rems(28.0))]))
            .role(Role::Region)
            .aria_label("Check your answers")
            .child(
                div()
                    .look(Look::new().hairline_b().border_color(theme().border).p_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Check your answers"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Status)
                            .child(review.read().message()),
                    ),
            )
            .child(div().children(
                (0..ENTRIES.len()).map(|index| EntryRow::new(base, review).key(index).index(index)),
            ))
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .p_4(),
                    )
                    .map(|parent| {
                        if review.read().stage == Stage::Sent {
                            return parent.child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| review.set(Review::new()))
                                    .child("New order"),
                            );
                        }
                        parent
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .cursor_pointer()
                                            .items_start()
                                            .gap_2p5()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        Checkbox::new()
                                            .look(Look::new().mt_0p5())
                                            .checked(review.read().has_agreed)
                                            .on_checked_change({
                                                let review = review.clone();
                                                move |next: bool| review.write().has_agreed = next
                                            }),
                                    )
                                    .child("Someone will be home to take the bread"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .disabled(!review.read().can_send())
                                    .on_click({
                                        let review = review.clone();
                                        move |_| review.write().stage = Stage::Sending
                                    })
                                    .when(review.read().stage == Stage::Sending, |parent| {
                                        parent.child(
                                            Spinner::new()
                                                .look(Look::new().size_4())
                                                .label("Sending"),
                                        )
                                    })
                                    .child("Send the order"),
                            )
                    }),
            )
    }
}
