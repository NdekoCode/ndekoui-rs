use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::command::CommandRoot;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, FileTextIcon, MessageCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    CommandGroup, CommandInput, CommandItem, CommandList, CommandShortcut,
};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::streamed_text::StreamedText;

use super::parts::looks::{foot_look, inner_look, palette_look};

#[derive(Clone)]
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

pub struct CommandPalette05 {
    key: Key,
}

component!(CommandPalette05);
ndekoui_gpui::default_new!(CommandPalette05);

#[allow(dead_code)]
impl CommandPalette05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Desk::default);
        use_cleanup_effect(window, cx, {
            let desk = desk.clone();
            move || {
                if !desk.read().is_thinking {
                    return;
                }
                let timer = start_timeout(
                    {
                        let desk = desk.clone();
                        move || desk.write().is_thinking = false
                    },
                    THINKING_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let press_key = {
            let desk = desk.clone();
            move |event: KeyDownEvent| {
                let is_leaving =
                    html::key_of(&event).to_string() == "Escape" && desk.peek().asked.is_some();
                if is_leaving {
                    stop_propagation();
                    desk.write().leave_answer();
                }
            }
        };
        let ask_query = {
            let desk = desk.clone();
            move |_: String| {
                let question = desk.peek().query.clone();
                desk.write().ask(question);
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(32.0)))
            .role(Role::Region)
            .aria_label("Handbooks")
            .child(
                html::tag()
                    .look(palette_look())
                    .on_key_down(press_key)
                    .child(
                        CommandRoot::new()
                            .look(inner_look())
                            .label("Search or ask")
                            .should_filter(false)
                            .child(
                                CommandInput::new()
                                    .placeholder("Search the handbooks or ask a question")
                                    .aria_label("Search or ask")
                                    .value(desk.read().query.clone())
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |next: String| desk.write().type_text(next)
                                    }),
                            )
                            .map(|parent| {
                                if desk.read().asked.is_some() {
                                    return parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_h_64()
                                                        .flex_col()
                                                        .gap_3()
                                                        .p_4()
                                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().items_start().gap_2())
                                                        .child(
                                                            Button::new()
                                                                .look(Look::new().mt_neg_1().ml_neg_1p5())
                                                                .variant(ButtonVariant::Ghost)
                                                                .size(ButtonSize::IconSm)
                                                                .aria_label("Back to the results")
                                                                .on_click({
                                                                    let desk = desk.clone();
                                                                    move |_| desk.write().leave_answer()
                                                                })
                                                                .child(ArrowLeftIcon::new()),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(FontWeight::MEDIUM)
                                                                        .balance(),
                                                                )
                                                                .child(desk.read().question()),
                                                        ),
                                                )
                                                .map(|parent| {
                                                    if desk.read().is_thinking {
                                                        return parent
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2()
                                                                            .text_size(px(13.0)),
                                                                    )
                                                                    .child(
                                                                        Spinner::new().look(Look::new().size_4()).label("Reading"),
                                                                    )
                                                                    .child("Reading the handbooks"),
                                                            );
                                                    }
                                                    parent
                                                        .children(
                                                            [desk.read().question()]
                                                                .into_iter()
                                                                .map(|question| {
                                                                    div()
                                                                        .id(question.clone())
                                                                        .look(
                                                                            Look::new().text_size(px(13.0)).line_height(relative(1.625)),
                                                                        )
                                                                        .child(
                                                                            StreamedText::new()
                                                                                .text(text_for(&question))
                                                                                .is_streaming(true)
                                                                                .is_active(true)
                                                                                .word_ms(WORD_MS),
                                                                        )
                                                                }),
                                                        )
                                                        .children(
                                                            source_for(&desk.read().question())
                                                                .into_iter()
                                                                .map(|source| {
                                                                    html::button()
                                                                        .key(source)
                                                                        .look(
                                                                            Look::new()
                                                                                .bg(theme().foreground.opacity(0.04))
                                                                                .mt_auto()
                                                                                .flex()
                                                                                .w_fit()
                                                                                .max_w_full()
                                                                                .cursor_pointer()
                                                                                .items_center()
                                                                                .gap_2()
                                                                                .rounded_full()
                                                                                .px_3()
                                                                                .py_1p5()
                                                                                .text_xs()
                                                                                .line_height(rems(1.0))
                                                                                .transition(Moves::COLORS, 150, Curve::Default)
                                                                                .hover(|look| look.bg(theme().foreground.opacity(0.07)))
                                                                                .focus_visible(|look| {
                                                                                    look.ring(px(3.0), theme().ring.opacity(0.4))
                                                                                })
                                                                                .svg_look(|look| look.size_3p5()),
                                                                        )
                                                                        .on_click({
                                                                            let desk = desk.clone();
                                                                            let source = source.clone();
                                                                            move |_| desk.write().opened = Some(source)
                                                                        })
                                                                        .child(FileTextIcon::new())
                                                                        .child(
                                                                            div()
                                                                                .look(
                                                                                    Look::new().truncate().font_weight(FontWeight::MEDIUM),
                                                                                )
                                                                                .child(ENTRIES[source].name),
                                                                        )
                                                                        .child(
                                                                            div()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .text_color(theme().muted_foreground)
                                                                                        .flex_shrink_0(),
                                                                                )
                                                                                .child(ENTRIES[source].place),
                                                                        )
                                                                }),
                                                        )
                                                }),
                                        );
                                }
                                parent
                                    .child(
                                        CommandList::new()
                                            .look(Look::new().h_64().max_h_auto())
                                            .map(|parent| {
                                                if desk.read().has_query() {
                                                    return parent
                                                        .child(
                                                            CommandGroup::new()
                                                                .heading("Ask")
                                                                .child(
                                                                    CommandItem::new()
                                                                        .value("ask the handbooks")
                                                                        .on_select(ask_query)
                                                                        .child(MessageCircleIcon::new())
                                                                        .child(
                                                                            div()
                                                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                                                .child(desk.read().query.clone()),
                                                                        )
                                                                        .child(CommandShortcut::new().child("Enter")),
                                                                ),
                                                        );
                                                }
                                                parent
                                                    .child(
                                                        CommandGroup::new()
                                                            .heading("People often ask")
                                                            .children(
                                                                SAMPLES
                                                                    .into_iter()
                                                                    .map(|sample| {
                                                                        CommandItem::new()
                                                                            .key(sample)
                                                                            .value(sample)
                                                                            .on_select({
                                                                                let desk = desk.clone();
                                                                                let sample = sample;
                                                                                move |_: String| desk.write().ask(sample.to_string())
                                                                            })
                                                                            .child(MessageCircleIcon::new())
                                                                            .child(div().look(Look::new().truncate()).child(sample))
                                                                    }),
                                                            ),
                                                    )
                                            })
                                            .child(
                                                CommandGroup::new()
                                                    .heading("Pages")
                                                    .children(
                                                        found_entries(&desk.read().query)
                                                            .into_iter()
                                                            .map(|index| {
                                                                CommandItem::new()
                                                                    .key(index)
                                                                    .value(ENTRIES[index].name)
                                                                    .on_select({
                                                                        let desk = desk.clone();
                                                                        let index = index.clone();
                                                                        move |_: String| desk.write().opened = Some(index)
                                                                    })
                                                                    .child(FileTextIcon::new())
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex_1().truncate())
                                                                            .child(ENTRIES[index].name),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(ENTRIES[index].place),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    )
                            })
                            .child(
                                div()
                                    .look(foot_look())
                                    .child(
                                        div()
                                            .look(Look::new().truncate())
                                            .role(Role::Status)
                                            .child(desk.read().message()),
                                    ),
                            ),
                    ),
            )
    }
}
