use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{FileTextIcon, SearchIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use super::parts::panel::{Meter, PanelCard, enter_look, hint_look, well_look};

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

fn hit_look_of(is_kept: bool) -> Look {
    let base = Look::new()
        .flex()
        .flex_col()
        .gap_2()
        .px_3()
        .py_3()
        .transition(Moves::COLORS, 200, Curve::Default);
    if is_kept {
        return cn([well_look(), base]);
    }
    cn([
        well_look(),
        base,
        Look::new().text_color(theme().muted_foreground),
    ])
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

pub struct AiStudio11 {
    key: Key,
}

component!(AiStudio11);
ndekoui_gpui::default_new!(AiStudio11);

#[allow(dead_code)]
impl AiStudio11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, || START_QUERY.to_string());
        let query = use_signal(window, cx, || START_QUERY.to_string());
        let least = use_signal(window, cx, || 0.5);
        let most = use_signal(window, cx, || 3_usize);
        let floor = least();
        let limit = most();
        let hits = ranked_hits(&query.read());
        let sent = sent_hits(&hits, floor, limit);
        let message = message_of(&query.read(), &sent);
        let search = {
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
                let next = draft.peek().trim().to_string();
                if !next.is_empty() {
                    query.set(next);
                }
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Retrieval inspector")
            .hint("See which passages a question finds, and what the model receives.")
            .note(
                "Scores are illustrative: they count shared words in a small fictional set.",
            )
            .child(
                control::form(
                    search,
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(
                            Input::new()
                                .value(draft())
                                .aria_label("Question")
                                .placeholder("Ask the documents")
                                .on_value_change(move |next: String| draft.set(next)),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .child(SearchIcon::new())
                                .child("Search"),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_5().sm(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().justify_between().text_size(px(13.0)),
                                    )
                                    .child(div().child("Lowest score"))
                                    .child(
                                        div()
                                            .look(Look::new().tabular())
                                            .child(score_label_of(floor)),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![floor])
                                    .min(0.0)
                                    .max(0.9)
                                    .step(0.05)
                                    .thumb_labels(vec!["Lowest score".to_string()])
                                    .on_value_change(move |next: Vec<f64>| least.set(next[0])),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().justify_between().text_size(px(13.0)),
                                    )
                                    .child(div().child("Passages at most"))
                                    .child(
                                        div().look(Look::new().tabular()).child(limit.to_string()),
                                    ),
                            )
                            .child(
                                Slider::new()
                                    .value(vec![limit as f64])
                                    .min(1.0)
                                    .max(6.0)
                                    .step(1.0)
                                    .thumb_labels(vec!["Passages at most".to_string()])
                                    .on_value_change(move |next: Vec<f64>| {
                                        most.set(next[0] as usize)
                                    }),
                            ),
                    ),
            )
            .child(
                Tabs::new()
                    .look(Look::new().gap_3())
                    .default_value("found")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                TabsList::new()
                                    .child(TabsTab::new().value("found").child("Found"))
                                    .child(TabsTab::new().value("sent").child("What was sent")),
                            )
                            .child(
                                div()
                                    .look(hint_look())
                                    .child(summary_of(sent.len(), tokens_of(&message))),
                            ),
                    )
                    .child(
                        TabsPanel::new()
                            .value("found")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .role(Role::List)
                                    .children(
                                        hits
                                            .iter()
                                            .enumerate()
                                            .map(|(position, hit)| {
                                                div()
                                                    .id(hit.chunk)
                                                    .look(hit_look_of(is_sent(hit, position, floor, limit)))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_wrap()
                                                                    .items_center()
                                                                    .gap_x_3()
                                                                    .gap_y_1p5()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .min_w_0()
                                                                            .items_center()
                                                                            .gap_1p5()
                                                                            .svg_look(|look| look.size_3p5()),
                                                                    )
                                                                    .child(FileTextIcon::new())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new().truncate().font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(CHUNKS[hit.chunk].file),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .flex_shrink_0(),
                                                                            )
                                                                            .child(CHUNKS[hit.chunk].place),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().tabular())
                                                                            .child(score_label_of(hit.score)),
                                                                    )
                                                                    .child(
                                                                        Badge::new()
                                                                            .variant(
                                                                                verdict_variant_of(verdict_of(hit, position, floor, limit)),
                                                                            )
                                                                            .child(verdict_of(hit, position, floor, limit)),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(Meter::new().value(hit.score * 100.0).label("Score"))
                                                    .child(
                                                        div()
                                                            .look(Look::new().text_size(px(13.0)))
                                                            .child(CHUNKS[hit.chunk].text),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        TabsPanel::new()
                            .value("sent")
                            .when(
                                sent.is_empty(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .py_6()
                                                        .text_center()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(
                                                    "No passage is close enough. The model only gets the instruction and the question.",
                                                ),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().font_family(MONO),
                                            cn([
                                                well_look(),
                                                enter_look(),
                                                Look::new()
                                                    .p_3()
                                                    .font_family(MONO)
                                                    .text_xs()
                                                    .line_height(relative(1.625))
                                                    .whitespace_normal(),
                                            ]),
                                        ]),
                                    )
                                    .child(message),
                            ),
                    ),
            )
    }
}
