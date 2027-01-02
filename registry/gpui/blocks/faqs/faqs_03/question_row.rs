use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, LinkIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::accordion::{AccordionContent, AccordionItem, AccordionTrigger};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::hash::anchor_of;
use super::marked_text::MarkedText;
use super::search::Hit;

const COPY_LABELS: [&str; 2] = ["Copy link", "Link copied"];

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn copy_labels() -> Vec<String> {
    let labels = COPY_LABELS.iter().map(|label| label.to_string());
    labels.collect()
}

pub struct QuestionRow {
    key: Key,
    hit: Hit,
    words: Vec<String>,
    is_trigger_pressed: bool,
    is_copy_pressed: bool,
    is_copied: bool,
    on_copy: EventHandler<&'static str>,
}

component!(QuestionRow);

#[allow(dead_code)]
impl QuestionRow {
    #[track_caller]
    pub fn new(hit: Hit, words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            hit,
            words,
            is_trigger_pressed: false,
            is_copy_pressed: false,
            is_copied: false,
            on_copy: Callback::new(|_| {}),
        }
    }

    pub fn is_trigger_pressed(mut self, is_trigger_pressed: bool) -> Self {
        self.is_trigger_pressed = is_trigger_pressed;
        self
    }

    pub fn is_copy_pressed(mut self, is_copy_pressed: bool) -> Self {
        self.is_copy_pressed = is_copy_pressed;
        self
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(&'static str) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }
}

impl RenderOnce for QuestionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            hit,
            words,
            is_trigger_pressed,
            is_copy_pressed,
            is_copied,
            on_copy,
            ..
        } = self;

        let question = hit.question;
        let is_searching = !words.is_empty();
        let misses_question = !hit.in_question;
        let matches_answer = hit.in_answer;
        let is_answer_only = is_searching && misses_question && matches_answer;
        let copy_label = copy_label_of(is_copied);
        let answer_words = words.clone();
        let anchor = anchor_of(question.id);
        let glyph_key = is_copied.to_string();
        let trigger_look = pressed_quiet_of(is_trigger_pressed);
        let trigger_look = cn([Look::new().text_sm().line_height(rems(1.25)), trigger_look]);
        let copy_look = pressed_quiet_of(is_copy_pressed);
        let copy_look = cn([
            Look::new().text_color(theme().muted_foreground).mt_3(),
            copy_look,
        ]);
        AccordionItem::new()
            .look(Look::new())
            .value(question.id)
            .id(anchor)
            .child(
                AccordionTrigger::new().look(trigger_look).child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                        .child(
                            div().look(Look::new().balance()).children(
                                MarkedText::new(words)
                                    .text(question.question)
                                    .roots(window, cx),
                            ),
                        )
                        .when(is_answer_only, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .child("Matches in the answer"),
                            )
                        }),
                ),
            )
            .child(
                AccordionContent::new()
                    .look(Look::new().px_1().text_sm().line_height(relative(1.625)))
                    .child(
                        div().children(
                            MarkedText::new(answer_words)
                                .text(question.answer)
                                .roots(window, cx),
                        ),
                    )
                    .child(
                        Button::new()
                            .look(copy_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_copy.call(question.id))
                            .child(Swap::new().swap_key(glyph_key).content(move || {
                                Roots::new()
                                    .when(is_copied, |parent| parent.child(CheckIcon::new()))
                                    .when(!is_copied, |parent| parent.child(LinkIcon::new()))
                            }))
                            .child(WordRoll::new().text(copy_label).labels(copy_labels())),
                    ),
            )
    }
}
