use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, SearchIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use super::parts::panel::{ENTER, HINT, Meter, PanelCard, WELL};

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
fn HitRow(
    chunk: usize,
    hits: Memo<Vec<Hit>>,
    least: RwSignal<f64>,
    most: RwSignal<usize>,
) -> impl IntoView {
    let place = Memo::new(move |_| {
        hits.with(|current| {
            let position = current.iter().position(|hit| hit.chunk == chunk);
            position.unwrap_or_default()
        })
    });
    let hit = Memo::new(move |_| hits.with(|current| current[place.get()].clone()));
    let is_kept = move || is_sent(&hit.get(), place.get(), least.get(), most.get());
    let verdict = move || verdict_of(&hit.get(), place.get(), least.get(), most.get());
    let variant = Signal::derive(move || verdict_variant_of(verdict()));
    let score = Signal::derive(move || hit.get().score * 100.0);
    let source = &CHUNKS[chunk];
    view! {
        <li class=move || hit_class_of(is_kept())>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-xs">
                <span class="flex min-w-0 items-center gap-1.5 [&_svg]:size-3.5">
                    <FileTextIcon />
                    <span class="truncate font-medium">{source.file}</span>
                    <span class="text-muted-foreground shrink-0">{source.place}</span>
                </span>
                <span class="ms-auto flex items-center gap-2">
                    <span class="tabular-nums">{move || score_label_of(hit.get().score)}</span>
                    <Badge variant=variant>{verdict}</Badge>
                </span>
            </div>
            <Meter value=score label="Score" />
            <p class="text-[13px] text-pretty">{source.text}</p>
        </li>
    }
}

#[component]
pub fn AiStudio11() -> impl IntoView {
    let draft = RwSignal::new(START_QUERY.to_string());
    let query = RwSignal::new(START_QUERY.to_string());
    let least = RwSignal::new(0.5);
    let most = RwSignal::new(3_usize);
    let hits = Memo::new(move |_| query.with(|text| ranked_hits(text)));
    let sent = Memo::new(move |_| hits.with(|current| sent_hits(current, least.get(), most.get())));
    let message =
        Memo::new(move |_| query.with(|text| sent.with(|current| message_of(text, current))));
    let search = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let next = draft.with_untracked(|text| text.trim().to_string());
        if !next.is_empty() {
            query.set(next);
        }
    };
    let change_draft = move |next: String| draft.set(next);
    let change_least = move |next: Vec<f64>| least.set(next[0]);
    let change_most = move |next: Vec<f64>| most.set(next[0] as usize);
    let least_value = Signal::derive(move || vec![least.get()]);
    let most_value = Signal::derive(move || vec![most.get() as f64]);
    let summary = move || {
        let tokens = message.with(|text| tokens_of(text));
        summary_of(sent.with(Vec::len), tokens)
    };

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Retrieval inspector"
            hint="See which passages a question finds, and what the model receives."
            note="Scores are illustrative: they count shared words in a small fictional set."
        >
            <form class="flex gap-2" on:submit=search>
                <Input
                    value=draft
                    attr:aria-label="Question"
                    attr:placeholder="Ask the documents"
                    on_value_change=change_draft
                />
                <Button r#type="submit">
                    <SearchIcon />
                    "Search"
                </Button>
            </form>
            <div class="grid gap-5 sm:grid-cols-2">
                <div class="flex flex-col gap-2.5">
                    <div class="flex justify-between text-[13px]">
                        <span>"Lowest score"</span>
                        <span class="tabular-nums">{move || score_label_of(least.get())}</span>
                    </div>
                    <Slider
                        value=least_value
                        min=0.0
                        max=0.9
                        step=0.05
                        thumb_labels=vec!["Lowest score".to_string()]
                        on_value_change=change_least
                    />
                </div>
                <div class="flex flex-col gap-2.5">
                    <div class="flex justify-between text-[13px]">
                        <span>"Passages at most"</span>
                        <span class="tabular-nums">{move || most.get()}</span>
                    </div>
                    <Slider
                        value=most_value
                        min=1.0
                        max=6.0
                        step=1.0
                        thumb_labels=vec!["Passages at most".to_string()]
                        on_value_change=change_most
                    />
                </div>
            </div>
            <Tabs default_value="found" class="gap-3">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <TabsList>
                        <TabsTab value="found">"Found"</TabsTab>
                        <TabsTab value="sent">"What was sent"</TabsTab>
                    </TabsList>
                    <span aria-live="polite" class=HINT>
                        {summary}
                    </span>
                </div>
                <TabsPanel value="found">
                    <ol class="flex flex-col gap-1.5">
                        <For each=move || hits.get() key=|hit| hit.chunk let:hit>
                            <HitRow chunk=hit.chunk hits=hits least=least most=most />
                        </For>
                    </ol>
                </TabsPanel>
                <TabsPanel value="sent">
                    <Show when=move || sent.with(Vec::is_empty)>
                        <p class="text-muted-foreground py-6 text-center text-[13px]">
                            "No passage is close enough. The model only gets the instruction and the question."
                        </p>
                    </Show>
                    <pre class=cn(
                        &[
                            WELL,
                            ENTER,
                            "p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap",
                        ],
                    )>{move || message.get()}</pre>
                </TabsPanel>
            </Tabs>
        </PanelCard>
    }
}
