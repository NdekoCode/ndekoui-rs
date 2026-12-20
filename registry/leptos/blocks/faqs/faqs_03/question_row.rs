use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, LinkIcon};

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
    #[prop(into)] hit: Signal<Hit>,
    #[prop(into)] words: Signal<Vec<String>>,
    #[prop(into)] is_trigger_pressed: Signal<bool>,
    #[prop(into)] is_copy_pressed: Signal<bool>,
    #[prop(into)] is_copied: Signal<bool>,
    on_copy: Callback<&'static str>,
) -> impl IntoView {
    // A row keeps its question; the search only changes what it matches.
    let question = hit.with_untracked(|hit| hit.question);
    let is_answer_only = Signal::derive(move || {
        let is_searching = words.with(|words| !words.is_empty());
        let misses_question = hit.with(|hit| !hit.in_question);
        let matches_answer = hit.with(|hit| hit.in_answer);
        is_searching && misses_question && matches_answer
    });
    let copy_label = Signal::derive(move || {
        let label = copy_label_of(is_copied.get());
        label.to_string()
    });
    let glyph_key = Signal::derive(move || is_copied.get().to_string());
    let trigger_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_trigger_pressed.get());
        cn(&["text-sm", pressed_look])
    });
    let copy_class = Signal::derive(move || {
        let pressed_look = pressed_quiet_of(is_copy_pressed.get());
        cn(&["text-muted-foreground mt-3", pressed_look])
    });
    view! {
        <AccordionItem value=question.id attr:id=anchor_of(question.id) class="scroll-mt-4">
            <AccordionTrigger class=trigger_class>
                <span class="flex min-w-0 flex-col gap-0.5">
                    <span class="text-balance">
                        <MarkedText text=question.question words=words />
                    </span>
                    <Show when=move || is_answer_only.get()>
                        <span class="text-muted-foreground text-xs font-normal">
                            "Matches in the answer"
                        </span>
                    </Show>
                </span>
            </AccordionTrigger>
            <AccordionContent class="px-1 text-sm leading-relaxed text-pretty">
                <p>
                    <MarkedText text=question.answer words=words />
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_copy.run(question.id)
                    class=copy_class
                >
                    <Swap swap_key=glyph_key>
                        <Show when=move || is_copied.get()>
                            <CheckIcon />
                        </Show>
                        <Show when=move || !is_copied.get()>
                            <LinkIcon />
                        </Show>
                    </Swap>
                    <WordRoll text=copy_label labels=copy_labels() />
                </Button>
            </AccordionContent>
        </AccordionItem>
    }
}
