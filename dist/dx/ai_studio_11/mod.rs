use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileTextIcon, SearchIcon};

use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::Button;
use crate::components::input::Input;
use crate::components::slider::Slider;
use crate::components::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use self::parts::panel::{ENTER, HINT, Meter, PanelCard, WELL};

const START_QUERY: &str = "How long can I keep a rented bike?";

const LETTERS_PER_TOKEN: usize = 4;

const INSTRUCTION: &str =
    "Answer from the passages below. Say so when they do not hold the answer.";

struct Chunk {
    file: &'static str,
    place: &'static str,
    keywords: &'static [&'static str],
    text: &'static str,
}

static CHUNKS: [Chunk; 6] = [
    Chunk {
        file: "rental-terms.pdf",
        place: "Page 3",
        keywords: &["long", "keep", "rented", "bike", "days", "rental", "return"],
        text: "A bike can be rented for up to 14 days. Longer rentals are agreed with the shop before the first day.",
    },
    Chunk {
        file: "rental-terms.pdf",
        place: "Page 4",
        keywords: &["late", "return", "bike", "fee", "keep", "cost"],
        text: "A bike returned late costs one more day for each day started, up to the price of a week.",
    },
    Chunk {
        file: "help-centre.md",
        place: "Extend a rental",
        keywords: &["extend", "long", "rental", "keep", "days"],
        text: "Open your booking and choose Extend. You see the free days and the new price before you confirm.",
    },
    Chunk {
        file: "help-centre.md",
        place: "Deposit",
        keywords: &["deposit", "pay", "cost", "card", "bike"],
        text: "We hold a deposit on your card and release it two working days after the bike is back.",
    },
    Chunk {
        file: "repairs.md",
        place: "Flat tyre",
        keywords: &["flat", "tyre", "repair", "bike", "broken"],
        text: "Each bike carries a small repair kit under the saddle. Call the shop if the wheel does not turn.",
    },
    Chunk {
        file: "team-handbook.pdf",
        place: "Page 12",
        keywords: &["holiday", "team", "days"],
        text: "Ask for holidays at least three weeks before the first day away.",
    },
];

#[derive(Clone, PartialEq)]
struct Hit {
    chunk: usize,
    score: f64,
}

fn asked_words(query: &str) -> Vec<String> {
    let lowered = query.to_lowercase();
    let words = lowered.split(|letter: char| !letter.is_alphanumeric());
    let long_words = words.filter(|word| word.len() > 2);
    long_words.map(String::from).collect()
}

fn score_of(chunk: &Chunk, words: &[String]) -> f64 {
    let matched = words
        .iter()
        .filter(|word| chunk.keywords.contains(&word.as_str()));
    let count = matched.count() as f64;
    if count == 0.0 {
        return 0.08;
    }
    let share = count / (count + 1.6);
    0.2 + share
}

fn ranked_hits(query: &str) -> Vec<Hit> {
    let words = asked_words(query);
    let mut hits = Vec::new();
    for (index, chunk) in CHUNKS.iter().enumerate() {
        hits.push(Hit {
            chunk: index,
            score: score_of(chunk, &words),
        });
    }
    hits.sort_by(|left, right| right.score.total_cmp(&left.score));
    hits
}

fn is_sent(hit: &Hit, position: usize, least: f64, most: usize) -> bool {
    let is_close = hit.score >= least;
    let has_room = position < most;
    is_close && has_room
}

fn sent_hits(hits: &[Hit], least: f64, most: usize) -> Vec<Hit> {
    let mut sent = Vec::new();
    for (position, hit) in hits.iter().enumerate() {
        if is_sent(hit, position, least, most) {
            sent.push(hit.clone());
        }
    }
    sent
}

fn verdict_of(hit: &Hit, position: usize, least: f64, most: usize) -> &'static str {
    if is_sent(hit, position, least, most) {
        return "Sent";
    }
    if hit.score < least {
        return "Too far";
    }
    "Over the limit"
}

fn verdict_variant_of(verdict: &str) -> BadgeVariant {
    if verdict == "Sent" {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn hit_class_of(is_kept: bool) -> String {
    let base = "flex flex-col gap-2 px-3 py-3 transition-colors duration-200";
    if is_kept {
        return cn(&[WELL, base]);
    }
    cn(&[WELL, base, "text-muted-foreground"])
}

fn tokens_of(text: &str) -> usize {
    text.len().div_ceil(LETTERS_PER_TOKEN)
}

fn message_of(query: &str, sent: &[Hit]) -> String {
    let mut parts = vec![INSTRUCTION.to_string()];
    for (index, hit) in sent.iter().enumerate() {
        let chunk = &CHUNKS[hit.chunk];
        let number = index + 1;
        parts.push(format!(
            "[{number}] {}, {}\n{}",
            chunk.file, chunk.place, chunk.text
        ));
    }
    parts.push(format!("Question: {query}"));
    parts.join("\n\n")
}

fn summary_of(sent: usize, tokens: usize) -> String {
    let passages = count_of(sent, "passage", None);
    format!("{passages} sent, about {tokens} tokens")
}

fn score_label_of(score: f64) -> String {
    format!("{score:.2}")
}

#[component]
pub fn AiStudio11() -> Element {
    let mut draft = use_signal(|| START_QUERY.to_string());
    let mut query = use_signal(|| START_QUERY.to_string());
    let mut least = use_signal(|| 0.5);
    let mut most = use_signal(|| 3_usize);
    let floor = least();
    let limit = most();
    let hits = ranked_hits(&query.read());
    let sent = sent_hits(&hits, floor, limit);
    let message = message_of(&query.read(), &sent);
    let search = move |event: FormEvent| {
        event.prevent_default();
        let next = draft.peek().trim().to_string();
        if !next.is_empty() {
            query.set(next);
        }
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Retrieval inspector",
            hint: "See which passages a question finds, and what the model receives.",
            note: "Scores are illustrative: they count shared words in a small fictional set.",
            form { class: "flex gap-2", onsubmit: search,
                Input {
                    value: draft(),
                    aria_label: "Question",
                    placeholder: "Ask the documents",
                    on_value_change: move |next: String| draft.set(next),
                }
                Button { r#type: "submit",
                    SearchIcon {}
                    "Search"
                }
            }
            div { class: "grid gap-5 sm:grid-cols-2",
                div { class: "flex flex-col gap-2.5",
                    div { class: "flex justify-between text-[13px]",
                        span { "Lowest score" }
                        span { class: "tabular-nums", {score_label_of(floor)} }
                    }
                    Slider {
                        value: vec![floor],
                        min: 0.0,
                        max: 0.9,
                        step: 0.05,
                        thumb_labels: vec!["Lowest score".to_string()],
                        on_value_change: move |next: Vec<f64>| least.set(next[0]),
                    }
                }
                div { class: "flex flex-col gap-2.5",
                    div { class: "flex justify-between text-[13px]",
                        span { "Passages at most" }
                        span { class: "tabular-nums", "{limit}" }
                    }
                    Slider {
                        value: vec![limit as f64],
                        min: 1.0,
                        max: 6.0,
                        step: 1.0,
                        thumb_labels: vec!["Passages at most".to_string()],
                        on_value_change: move |next: Vec<f64>| most.set(next[0] as usize),
                    }
                }
            }
            Tabs { default_value: "found", class: "gap-3",
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    TabsList {
                        TabsTab { value: "found", "Found" }
                        TabsTab { value: "sent", "What was sent" }
                    }
                    span { "aria-live": "polite", class: HINT, {summary_of(sent.len(), tokens_of(&message))} }
                }
                TabsPanel { value: "found",
                    ol { class: "flex flex-col gap-1.5",
                        for (position, hit) in hits.iter().enumerate() {
                            li {
                                key: "{hit.chunk}",
                                class: hit_class_of(is_sent(hit, position, floor, limit)),
                                div { class: "flex flex-wrap items-center gap-x-3 gap-y-1.5 text-xs",
                                    span { class: "flex min-w-0 items-center gap-1.5 [&_svg]:size-3.5",
                                        FileTextIcon {}
                                        span { class: "truncate font-medium", "{CHUNKS[hit.chunk].file}" }
                                        span { class: "text-muted-foreground shrink-0", "{CHUNKS[hit.chunk].place}" }
                                    }
                                    span { class: "ms-auto flex items-center gap-2",
                                        span { class: "tabular-nums", {score_label_of(hit.score)} }
                                        Badge {
                                            variant: verdict_variant_of(verdict_of(hit, position, floor, limit)),
                                            {verdict_of(hit, position, floor, limit)}
                                        }
                                    }
                                }
                                Meter { value: hit.score * 100.0, label: "Score" }
                                p { class: "text-[13px] text-pretty", "{CHUNKS[hit.chunk].text}" }
                            }
                        }
                    }
                }
                TabsPanel { value: "sent",
                    if sent.is_empty() {
                        p { class: "text-muted-foreground py-6 text-center text-[13px]",
                            "No passage is close enough. The model only gets the instruction and the question."
                        }
                    }
                    pre { class: cn(&[WELL, ENTER, "p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap"]),
                        "{message}"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
