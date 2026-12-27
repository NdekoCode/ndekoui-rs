use dioxus::prelude::*;
use ndekoui_dioxus::command::CommandRoot;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowLeftIcon, FileTextIcon, MessageCircleIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::command::{
    CommandGroup, CommandInput, CommandItem, CommandList, CommandShortcut,
};
use crate::components::spinner::Spinner;
use crate::components::streamed_text::StreamedText;

use self::parts::looks::{FOOT, INNER, PALETTE};

struct Entry {
    name: &'static str,
    place: &'static str,
}

const ENTRIES: [Entry; 6] = [
    Entry {
        name: "How we store flour",
        place: "Kitchen guide",
    },
    Entry {
        name: "Cleaning the ovens",
        place: "Kitchen guide",
    },
    Entry {
        name: "Holiday requests",
        place: "Team handbook",
    },
    Entry {
        name: "Late deliveries",
        place: "Van handbook",
    },
    Entry {
        name: "Refunds at the counter",
        place: "Shop handbook",
    },
    Entry {
        name: "Allergens in our bread",
        place: "Kitchen guide",
    },
];

struct Answer {
    words: &'static [&'static str],
    text: &'static str,
    source: usize,
}

const ANSWERS: [Answer; 4] = [
    Answer {
        words: &["flour", "store", "keep"],
        text: "Flour stays in the dry room, on the second shelf or higher, and the oldest bag is used first. An open bag goes in a closed bin within the day.",
        source: 0,
    },
    Answer {
        words: &["holiday", "days", "off", "vacation"],
        text: "Ask at least three weeks ahead with the holiday form. Two bakers from the same shift cannot be away together in December.",
        source: 2,
    },
    Answer {
        words: &["refund", "money", "return"],
        text: "Bread bought the same day is refunded at the counter without a receipt. For cakes, keep the box and write the reason on the slip.",
        source: 4,
    },
    Answer {
        words: &["allergen", "nut", "gluten", "sesame"],
        text: "Every loaf contains gluten. The spelt loaf and the almond biscuits also touch nuts and sesame, and the list hangs beside the till.",
        source: 5,
    },
];

const SAMPLES: [&str; 3] = [
    "How many holidays can I take together?",
    "Where do we keep the flour?",
    "Can a cake be refunded?",
];

const NO_ANSWER: &str =
    "The handbooks do not say anything about that. Try other words, or ask Ines at the counter.";

const THINKING_MS: u64 = 900;

const WORD_MS: u32 = 45;

fn answer_of(question: &str) -> Option<&'static Answer> {
    let question = question.to_lowercase();
    let mut answers = ANSWERS.iter();
    answers.find(|answer| answer.words.iter().any(|word| question.contains(word)))
}

fn text_for(question: &str) -> &'static str {
    let answer = answer_of(question);
    answer.map(|answer| answer.text).unwrap_or(NO_ANSWER)
}

fn source_for(question: &str) -> Option<usize> {
    answer_of(question).map(|answer| answer.source)
}

fn found_entries(query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let matches = |index: &usize| {
        let name = ENTRIES[*index].name.to_lowercase();
        name.contains(&query)
    };
    (0..ENTRIES.len()).filter(matches).collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Desk {
    query: String,
    asked: Option<String>,
    is_thinking: bool,
    opened: Option<usize>,
}

impl Desk {
    fn type_text(&mut self, text: String) {
        self.query = text;
        self.asked = None;
        self.is_thinking = false;
    }

    fn ask(&mut self, question: String) {
        if question.trim().is_empty() {
            return;
        }
        self.query = question.clone();
        self.asked = Some(question);
        self.is_thinking = true;
        self.opened = None;
    }

    fn leave_answer(&mut self) {
        self.asked = None;
        self.is_thinking = false;
    }

    fn question(&self) -> String {
        self.asked.clone().unwrap_or_default()
    }

    fn has_query(&self) -> bool {
        !self.query.trim().is_empty()
    }

    fn message(&self) -> String {
        match self.opened {
            Some(index) => format!("{} is open", ENTRIES[index].name),
            None => "Answers come from the four handbooks only".to_string(),
        }
    }
}

#[component]
pub fn CommandPalette05() -> Element {
    let mut desk = use_signal(Desk::default);
    use_cleanup_effect(move || {
        if !desk.read().is_thinking {
            return;
        }
        let timer = start_timeout(move || desk.write().is_thinking = false, THINKING_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: KeyboardEvent| {
        let is_leaving = event.key().to_string() == "Escape" && desk.peek().asked.is_some();
        if is_leaving {
            event.stop_propagation();
            desk.write().leave_answer();
        }
    };
    let ask_query = move |_: String| {
        let question = desk.peek().query.clone();
        desk.write().ask(question);
    };
    rsx! {
        section { aria_label: "Handbooks", class: "w-full max-w-lg",
            div { class: PALETTE, onkeydown: press_key,
                CommandRoot { label: "Search or ask", should_filter: false, class: INNER,
                    CommandInput {
                        placeholder: "Search the handbooks or ask a question",
                        aria_label: "Search or ask",
                        value: desk.read().query.clone(),
                        on_value_change: move |next: String| desk.write().type_text(next),
                    }
                    if desk.read().asked.is_some() {
                        div {
                            class: "flex min-h-64 flex-col gap-3 p-4 transition-opacity duration-200 starting:opacity-0",
                            aria_live: "polite",
                            div { class: "flex items-start gap-2",
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    class: "-mt-1 -ml-1.5",
                                    aria_label: "Back to the results",
                                    onclick: move |_| desk.write().leave_answer(),
                                    ArrowLeftIcon {}
                                }
                                h3 { class: "text-sm font-medium text-balance",
                                    {desk.read().question()}
                                }
                            }
                            if desk.read().is_thinking {
                                p {
                                    class: "text-muted-foreground flex items-center gap-2 text-[13px]",
                                    Spinner { class: "size-4", label: "Reading" }
                                    "Reading the handbooks"
                                }
                            } else {
                                for question in [desk.read().question()] {
                                    div {
                                        key: "{question}",
                                        class: "text-[13px] leading-relaxed text-pretty",
                                        StreamedText {
                                            text: text_for(&question),
                                            is_streaming: true,
                                            is_active: true,
                                            word_ms: WORD_MS,
                                        }
                                    }
                                }
                                for source in source_for(&desk.read().question()) {
                                    button {
                                        key: "{source}",
                                        r#type: "button",
                                        class: "bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/40 mt-auto flex w-fit max-w-full cursor-pointer items-center gap-2 rounded-full px-3 py-1.5 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-3.5",
                                        onclick: move |_| desk.write().opened = Some(source),
                                        FileTextIcon {}
                                        span { class: "truncate font-medium",
                                            {ENTRIES[source].name}
                                        }
                                        span { class: "text-muted-foreground shrink-0",
                                            {ENTRIES[source].place}
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        CommandList { class: "h-64 max-h-none",
                            if desk.read().has_query() {
                                CommandGroup { heading: "Ask",
                                    CommandItem { value: "ask the handbooks", on_select: ask_query,
                                        MessageCircleIcon {}
                                        span { class: "min-w-0 flex-1 truncate",
                                            {desk.read().query.clone()}
                                        }
                                        CommandShortcut { "Enter" }
                                    }
                                }
                            } else {
                                CommandGroup { heading: "People often ask",
                                    for sample in SAMPLES {
                                        CommandItem {
                                            key: "{sample}",
                                            value: sample,
                                            on_select: move |_: String| desk.write().ask(sample.to_string()),
                                            MessageCircleIcon {}
                                            span { class: "truncate", {sample} }
                                        }
                                    }
                                }
                            }
                            CommandGroup { heading: "Pages",
                                for index in found_entries(&desk.read().query) {
                                    CommandItem {
                                        key: "{index}",
                                        value: ENTRIES[index].name,
                                        on_select: move |_: String| desk.write().opened = Some(index),
                                        FileTextIcon {}
                                        span { class: "flex-1 truncate", {ENTRIES[index].name} }
                                        span { class: "text-muted-foreground text-xs",
                                            {ENTRIES[index].place}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: FOOT,
                        p { role: "status", class: "truncate", {desk.read().message()} }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
