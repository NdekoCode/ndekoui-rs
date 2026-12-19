use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::StreamedInk;

use super::data::{SUGGESTIONS, SuggestionId, answer_text_of};
use super::session::AnswerId;

const WORD_MS: u32 = 38;

/// The question field over the suggested questions, and the answer that
/// folds open under them, its words inking in one after the other.
#[component]
pub fn AskBar(
    question: String,
    #[props(!optional)] answer_id: Option<AnswerId>,
    is_streaming: bool,
    is_ask_pressed: bool,
    on_type: EventHandler<String>,
    on_ask: EventHandler<()>,
    on_pick: EventHandler<SuggestionId>,
) -> Element {
    let field_id = use_id();
    let answer_region_id = use_id();
    let has_answer = answer_id.is_some();
    let answer_text = answer_id.map(answer_text_of);
    let ask_class = cn(&["h-10 shrink-0", pressed_solid_of(is_ask_pressed)]);
    let ask = move |event: FormEvent| {
        event.prevent_default();
        on_ask.call(());
    };
    rsx! {
        section { aria_label: "Ask", class: "flex flex-col gap-3",
            form { onsubmit: ask, class: "flex items-center gap-2",
                div { class: "relative min-w-0 flex-1",
                    label { r#for: field_id.clone(), class: "sr-only",
                        "Ask about your runs, tasks and spend"
                    }
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2" }
                    Input {
                        id: field_id.clone(),
                        autocomplete: "off",
                        placeholder: "Ask about your runs, tasks and spend",
                        value: question,
                        aria_controls: answer_region_id.clone(),
                        on_value_change: on_type,
                        class: "h-10 rounded-lg ps-9",
                    }
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    class: ask_class,
                    "Ask"
                }
            }
            ul {
                aria_label: "Suggested questions",
                class: "flex flex-wrap gap-1.5",
                for suggestion in SUGGESTIONS.iter() {
                    li { key: "{suggestion.label}",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_pick.call(suggestion.id),
                            "{suggestion.label}"
                        }
                    }
                }
            }
            Fold { open: has_answer, id: answer_region_id,
                // The answer draws again for each new answer, as React keys
                // it by its id, so its words ink in again.
                for text in answer_text {
                    div {
                        key: "{text}",
                        class: "bg-foreground/[0.04] flex flex-col gap-1 rounded-lg p-3",
                        p { class: "text-muted-foreground text-xs", "Answer" }
                        p { class: "max-w-prose text-[13px] leading-relaxed text-pretty",
                            StreamedInk {
                                text,
                                is_streaming,
                                word_ms: WORD_MS,
                            }
                        }
                    }
                }
            }
        }
    }
}
