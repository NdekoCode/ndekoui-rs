use std::collections::HashSet;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FileTextIcon, MailIcon, MessageSquareTextIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::words::{count_of, leading_space_of, noun_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::live_region::LiveRegion;

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::passage_words::{PassagePiece, bare_word_of, space_runs_of};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-[44rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const QUESTION_BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[85%] rounded-xl px-3.5 py-2 text-sm leading-relaxed text-balance";

const SEGMENT: &str =
    "h-1.5 flex-1 rounded-full transition-[opacity,scale] duration-200 ease-(--ease-out-strong)";

const MARK: &str = "keycap-3d focus-visible:ring-ring/25 relative ms-1 inline-flex h-4 min-w-4 cursor-pointer items-center justify-center rounded-[4px] px-1 align-[0.12em] text-[10px] leading-none font-medium tabular-nums transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const MARK_OVERLAY: &str = "bg-primary/15 pointer-events-none absolute inset-0 rounded-[inherit] transition-opacity duration-150";

const SOURCE_CARD: &str = "rounded-xl p-3 transition-[background-color,box-shadow,translate] duration-200 ease-(--ease-out-strong)";

const SENTENCE_TINT: &str = "rounded-[4px] box-decoration-clone px-0.5 transition-colors duration-200 ease-(--ease-out-strong)";

const SHARED_WORD: &str = "bg-primary/15 text-foreground rounded-[3px] px-px";

const QUESTION: &str = "What changed in the Brightmoor contract for Q3?";

const STOP_WORDS: [&str; 28] = [
    "a", "also", "an", "and", "are", "as", "at", "be", "by", "each", "for", "from", "in", "is",
    "it", "its", "of", "on", "or", "that", "the", "this", "to", "up", "was", "will", "with",
    "your",
];

const MIN_WORD_LENGTH: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceKind {
    Pdf,
    Email,
    Notes,
}

/// A source the answer rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GroundingSource {
    id: &'static str,
    kind: SourceKind,
    title: &'static str,
    /// Where in the source, in a few words: "PDF, clause 4".
    meta: &'static str,
}

/// The passage of a source a sentence rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Citation {
    source_id: &'static str,
    passage: &'static str,
}

/// A sentence of the answer. Without a citation, it is a claim nothing
/// backs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GroundedSentence {
    id: &'static str,
    text: &'static str,
    citation: Option<Citation>,
}

/// A passage shown under its source, beside the sentence it backs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShownPassage {
    passage: &'static str,
    sentence: &'static str,
}

const SOURCES: [GroundingSource; 3] = [
    GroundingSource {
        id: "contract",
        kind: SourceKind::Pdf,
        title: "Q3 supply contract",
        meta: "PDF, clause 4",
    },
    GroundingSource {
        id: "email",
        kind: SourceKind::Email,
        title: "Email from Dana Reyes",
        meta: "Email, 14 Oct",
    },
    GroundingSource {
        id: "notes",
        kind: SourceKind::Notes,
        title: "Account review call",
        meta: "Call notes, 20 Oct",
    },
];

const SENTENCES: [GroundedSentence; 5] = [
    GroundedSentence {
        id: "fee",
        text: "The Q3 contract moves bulk orders to a flat pallet fee of 18.40 EUR.",
        citation: Some(Citation {
            source_id: "contract",
            passage: "4.2 From 1 October, bulk orders of 40 pallets or more are billed a flat pallet fee of 18.40 EUR.",
        }),
    },
    GroundedSentence {
        id: "tiers",
        text: "Orders under 40 pallets keep the tiered rate from Annex B.",
        citation: Some(Citation {
            source_id: "contract",
            passage: "4.3 Orders under 40 pallets keep the tiered rate set out in Annex B.",
        }),
    },
    GroundedSentence {
        id: "terms",
        text: "Payment terms move from 30 to 45 days, starting with the October invoices.",
        citation: Some(Citation {
            source_id: "email",
            passage: "We can move your payment terms from 30 to 45 days, starting with the October invoices.",
        }),
    },
    GroundedSentence {
        id: "returns",
        text: "Brightmoor also covers returns damaged in transit, up to 2% of each order.",
        citation: Some(Citation {
            source_id: "notes",
            passage: "Dana confirmed Brightmoor will cover returns damaged in transit, up to 2% of each order value.",
        }),
    },
    GroundedSentence {
        id: "cheapest",
        text: "That makes Brightmoor the cheapest supplier in the region.",
        citation: None,
    },
];

fn kind_icon_of(kind: SourceKind) -> AnyView {
    match kind {
        SourceKind::Pdf => view! { <FileTextIcon class="size-3.5" /> }.into_any(),
        SourceKind::Email => view! { <MailIcon class="size-3.5" /> }.into_any(),
        SourceKind::Notes => view! { <MessageSquareTextIcon class="size-3.5" /> }.into_any(),
    }
}

fn is_key_word(normal: &str) -> bool {
    let is_stop_word = STOP_WORDS.contains(&normal);
    let length = normal.chars().count();
    let is_too_short = length < MIN_WORD_LENGTH;
    let is_noise = is_stop_word || is_too_short;
    !is_noise
}

fn key_words_of(text: &str) -> HashSet<String> {
    let mut keys = HashSet::new();
    for word in text.split_whitespace() {
        let normal = bare_word_of(word);
        if is_key_word(&normal) {
            keys.insert(normal);
        }
    }
    keys
}

/// `passage` cut into its words and spaces, each word marked when the
/// sentence uses it too.
fn shared_pieces_of(passage: &str, sentence: &str) -> Vec<PassagePiece> {
    let keys = key_words_of(sentence);
    let mut pieces = Vec::new();
    for text in space_runs_of(passage) {
        let normal = bare_word_of(&text);
        let is_match = keys.contains(&normal);
        pieces.push(PassagePiece { text, is_match });
    }
    pieces
}

fn shared_count_of(pieces: &[PassagePiece]) -> usize {
    pieces.iter().filter(|piece| piece.is_match).count()
}

fn is_backed(sentence: &GroundedSentence) -> bool {
    sentence.citation.is_some()
}

fn backed_count_of() -> usize {
    SENTENCES
        .iter()
        .filter(|sentence| is_backed(sentence))
        .count()
}

fn source_number_of(source_id: &str) -> usize {
    let index = SOURCES.iter().position(|source| source.id == source_id);
    let Some(index) = index else {
        return 0;
    };
    index + 1
}

fn source_of(source_id: &str) -> Option<GroundingSource> {
    SOURCES.into_iter().find(|source| source.id == source_id)
}

fn backing_words_of(total: usize) -> String {
    let noun = noun_of(total, "sentence", None);
    format!(" of {total} {noun} backed by a source")
}

fn tint_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "bg-primary/12";
    }
    "bg-transparent"
}

fn mark_tone_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn overlay_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "opacity-100";
    }
    "opacity-0"
}

fn segment_tone_of(is_lit: bool, has_active: bool) -> &'static str {
    if is_lit {
        return "opacity-100 scale-y-150";
    }
    if has_active {
        return "opacity-45";
    }
    "opacity-100"
}

fn segment_style_of(sentence: &GroundedSentence) -> Option<String> {
    if is_backed(sentence) {
        return None;
    }
    let hatch = hatch_of("var(--muted-foreground)", 55.0);
    Some(format!("background-image:{hatch}"))
}

fn segment_fill_of(sentence: &GroundedSentence) -> &'static str {
    if is_backed(sentence) {
        return "bg-primary";
    }
    "bg-foreground/[0.06]"
}

fn source_surface_of(is_raised: bool) -> &'static str {
    if is_raised {
        return "surface-raised -translate-y-0.5";
    }
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] translate-y-0"
}

/// The space before the sentence at `index`, as a text only when there is
/// one: Leptos writes an empty text as a space on the server.
fn space_before(index: usize) -> Option<&'static str> {
    let space = leading_space_of(index);
    if space.is_empty() {
        return None;
    }
    Some(space)
}

fn sentence_of(id: Option<&'static str>) -> Option<GroundedSentence> {
    let id = id?;
    SENTENCES.into_iter().find(|sentence| sentence.id == id)
}

fn shown_passage_of(
    source: &GroundingSource,
    sentence: Option<GroundedSentence>,
) -> Option<ShownPassage> {
    let sentence = sentence?;
    let citation = sentence.citation?;
    if citation.source_id != source.id {
        return None;
    }
    Some(ShownPassage {
        passage: citation.passage,
        sentence: sentence.text,
    })
}

fn announcement_of(sentence: Option<GroundedSentence>) -> String {
    let Some(sentence) = sentence else {
        return String::new();
    };
    let Some(citation) = sentence.citation else {
        return String::new();
    };
    let Some(source) = source_of(citation.source_id) else {
        return String::new();
    };
    format!("{}: {}", source.title, citation.passage)
}

fn card_id_of(base_id: &str, source_id: &str) -> String {
    format!("{base_id}-source-{source_id}")
}

fn unpinned_of(current: Option<&'static str>, sentence_id: &'static str) -> Option<&'static str> {
    if current == Some(sentence_id) {
        return None;
    }
    current
}

fn toggled_pin_of(
    current: Option<&'static str>,
    sentence_id: &'static str,
) -> Option<&'static str> {
    if current == Some(sentence_id) {
        return None;
    }
    Some(sentence_id)
}

/// How many sentences a source backs, and a segment for each sentence.
#[component]
fn BackingLine(active_id: Signal<Option<&'static str>>) -> impl IntoView {
    let backed_count = backed_count_of() as f64;
    let words = backing_words_of(SENTENCES.len());
    let has_active = move || active_id.get().is_some();
    let segments = SENTENCES
        .into_iter()
        .map(|sentence| {
            let is_lit = move || active_id.get() == Some(sentence.id);
            let classes = move || {
                let fill = segment_fill_of(&sentence);
                let tone = segment_tone_of(is_lit(), has_active());
                cn(&[SEGMENT, fill, tone])
            };
            view! { <span style=segment_style_of(&sentence) class=classes /> }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-2">
            <p class="text-muted-foreground text-xs">
                <MotionNumber value=backed_count class="text-foreground" />
                {words}
            </p>
            <span aria-hidden="true" class="flex h-2 items-center gap-1">
                {segments}
            </span>
        </div>
    }
}

/// The number after a sentence: it shows the passage of its source while
/// pointed at or focused, and keeps it open once clicked.
#[component]
fn GroundingMark(
    number: usize,
    source: GroundingSource,
    #[prop(into)] is_lit: Signal<bool>,
    card_id: String,
    on_enter: Callback<()>,
    on_leave: Callback<()>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let label = format!("Source {number}: {}", source.title);
    let expanded = move || is_lit.get().to_string();
    let classes = move || cn(&[MARK, mark_tone_of(is_lit.get())]);
    let overlay_classes = move || cn(&[MARK_OVERLAY, overlay_of(is_lit.get())]);
    view! {
        <button
            type="button"
            aria-label=label
            aria-expanded=expanded
            aria-controls=card_id
            on:pointerenter=move |_| on_enter.run(())
            on:pointerleave=move |_| on_leave.run(())
            on:focus=move |_| on_enter.run(())
            on:blur=move |_| on_leave.run(())
            on:click=move |_| on_toggle.run(())
            class=classes
        >
            <span aria-hidden="true" class=overlay_classes />
            <span class="relative">{number}</span>
        </button>
    }
}

/// The passage a sentence rests on, with the words they share marked.
#[component]
fn Passage(shown: ShownPassage) -> impl IntoView {
    let pieces = shared_pieces_of(shown.passage, shown.sentence);
    let shared_count = shared_count_of(&pieces);
    let word_count = count_of(shared_count, "word", None);
    let shared_line = format!("{word_count} shared with the sentence");
    let runs = pieces
        .into_iter()
        .map(|piece| {
            if piece.is_match {
                return view! { <mark class=SHARED_WORD>{piece.text}</mark> }.into_any();
            }
            view! { <span>{piece.text}</span> }.into_any()
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-1.5 transition-opacity duration-200 starting:opacity-0">
            <blockquote class="border-foreground/10 text-foreground/85 border-s-2 ps-3 text-[13px] leading-relaxed">
                {runs}
            </blockquote>
            <p class="text-muted-foreground text-xs">{shared_line}</p>
        </div>
    }
}

/// A source, raised with its passage while a sentence it backs is active.
#[component]
fn SourceCard(
    source: GroundingSource,
    number: usize,
    card_id: String,
    active_sentence: Signal<Option<GroundedSentence>>,
) -> impl IntoView {
    let shown = move || shown_passage_of(&source, active_sentence.get());
    let classes = move || {
        let is_raised = shown().is_some();
        cn(&[SOURCE_CARD, source_surface_of(is_raised)])
    };
    let passage = move || shown().map(|shown| view! { <Passage shown=shown /> });
    view! {
        <li id=card_id class=classes>
            <AnimatedSize>
                <div class="flex flex-col gap-2">
                    <div class="flex items-center gap-2">
                        <span class="keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md">
                            {kind_icon_of(source.kind)}
                        </span>
                        <span class="flex min-w-0 flex-1 flex-col">
                            <span class="truncate text-[13px] font-medium">{source.title}</span>
                            <span class="text-muted-foreground truncate text-xs">{source.meta}</span>
                        </span>
                        <span class="keycap-3d text-muted-foreground inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-[4px] px-1 text-[10px] tabular-nums">
                            {number}
                        </span>
                    </div>
                    {passage}
                </div>
            </AnimatedSize>
        </li>
    }
}

/// An answer whose sentences each point at the passage that backs them:
/// a mark shows the passage under its source, a click keeps it open, and
/// Escape lets it go.
#[component]
fn GroundedAnswer(#[prop(into)] class: String) -> impl IntoView {
    let hovered_id = RwSignal::new(None::<&'static str>);
    let pinned_id = RwSignal::new(None::<&'static str>);
    let base_id = StoredValue::new(use_id());
    let active_id = Signal::derive(move || {
        let hovered = hovered_id.get();
        hovered.or_else(|| pinned_id.get())
    });
    let active_sentence = Signal::derive(move || sentence_of(active_id.get()));
    let announcement = Signal::derive(move || announcement_of(active_sentence.get()));
    let unpin_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let has_pin = pinned_id.get_untracked().is_some();
        if is_escape && has_pin {
            event.prevent_default();
            pinned_id.set(None);
        }
    };
    let sentences = SENTENCES
        .into_iter()
        .enumerate()
        .map(|(index, sentence)| {
            let leading_space = space_before(index);
            let Some(citation) = sentence.citation else {
                return view! {
                    <span>
                        {leading_space}
                        <span class="decoration-muted-foreground/70 underline decoration-dotted decoration-1 underline-offset-4">
                            {sentence.text}
                        </span>
                        <span class="sr-only">" (no source backs this)"</span>
                    </span>
                }
                .into_any();
            };
            let is_lit = Signal::derive(move || active_id.get() == Some(sentence.id));
            let tint_classes = move || cn(&[SENTENCE_TINT, tint_of(is_lit.get())]);
            let number = source_number_of(citation.source_id);
            let mark = source_of(citation.source_id).map(|source| {
                let card_id = card_id_of(&base_id.get_value(), source.id);
                let enter = Callback::new(move |()| hovered_id.set(Some(sentence.id)));
                let leave = Callback::new(move |()| {
                    hovered_id.update(|current| *current = unpinned_of(*current, sentence.id));
                });
                let toggle = Callback::new(move |()| {
                    pinned_id.update(|current| *current = toggled_pin_of(*current, sentence.id));
                });
                view! {
                    <GroundingMark
                        number=number
                        source=source
                        is_lit=is_lit
                        card_id=card_id
                        on_enter=enter
                        on_leave=leave
                        on_toggle=toggle
                    />
                }
            });
            view! {
                <span>
                    {leading_space}
                    <span class=tint_classes>{sentence.text}</span>
                    {mark}
                </span>
            }
            .into_any()
        })
        .collect_view();
    let cards = SOURCES
        .into_iter()
        .enumerate()
        .map(|(index, source)| {
            let card_id = card_id_of(&base_id.get_value(), source.id);
            let number = index + 1;
            view! {
                <SourceCard
                    source=source
                    number=number
                    card_id=card_id
                    active_sentence=active_sentence
                />
            }
        })
        .collect_view();
    let classes = cn(&["@container", &class]);
    view! {
        <div on:keydown=unpin_on_escape class=classes>
            <div class="grid grid-cols-1 gap-4 @xl:grid-cols-[minmax(0,1fr)_15rem]">
                <div class="flex min-w-0 flex-col gap-3">
                    <BackingLine active_id=active_id />
                    <p class="text-sm leading-7">{sentences}</p>
                    <p class="text-muted-foreground text-xs">
                        "Point at or focus a mark to see its passage. A click keeps it open, Escape lets it go."
                    </p>
                </div>
                <ul aria-label="Sources" class="flex flex-col gap-2 self-start">
                    {cards}
                </ul>
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}

/// An answer grounded in its sources: each sentence carries the number of
/// the source that backs it, the passage shows on demand with the shared
/// words marked, and a line counts the sentences nothing backs.
#[component]
pub fn Answer02() -> impl IntoView {
    view! {
        <div class=CARD>
            <div class="flex justify-end">
                <p class=QUESTION_BUBBLE>{QUESTION}</p>
            </div>
            <div class="flex items-start gap-2.5">
                <LabTile lab=LabId::Anthropic class="mt-0.5" />
                <GroundedAnswer class="min-w-0 flex-1" />
            </div>
        </div>
    }
}
