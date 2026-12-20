use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, LinkIcon};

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

/// One question of the list: its words marked by the search, a note when only the answer
/// matches, and a button in the answer that copies the link to it.
#[component]
pub fn QuestionRow(
    hit: Hit,
    words: Vec<String>,
    is_trigger_pressed: bool,
    is_copy_pressed: bool,
    is_copied: bool,
    on_copy: EventHandler<&'static str>,
) -> Element {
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
    let trigger_class = cn(&["text-sm", trigger_look]);
    let copy_look = pressed_quiet_of(is_copy_pressed);
    let copy_class = cn(&["text-muted-foreground mt-3", copy_look]);
    rsx! {
        AccordionItem { value: "{question.id}", id: "{anchor}", class: "scroll-mt-4",
            AccordionTrigger { class: trigger_class,
                span { class: "flex min-w-0 flex-col gap-0.5",
                    span { class: "text-balance",
                        MarkedText { text: question.question, words }
                    }
                    if is_answer_only {
                        span { class: "text-muted-foreground text-xs font-normal",
                            "Matches in the answer"
                        }
                    }
                }
            }
            AccordionContent { class: "px-1 text-sm leading-relaxed text-pretty",
                p {
                    MarkedText { text: question.answer, words: answer_words }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_copy.call(question.id),
                    class: copy_class,
                    Swap { swap_key: glyph_key,
                        if is_copied {
                            CheckIcon {}
                        }
                        if !is_copied {
                            LinkIcon {}
                        }
                    }
                    WordRoll { text: copy_label, labels: copy_labels() }
                }
            }
        }
    }
}
