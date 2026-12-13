use leptos::attr::custom::custom_attribute;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FileTextIcon, MailIcon, MessageSquareTextIcon};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::{leading_space_of, noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};
use crate::components::ui::switch::Switch;

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::passage_words::{PassagePiece, key_words_of, passage_pieces_of};

const ROOT: &str = "flex min-h-[46rem] w-full max-w-[44rem] flex-col gap-2";

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const QUESTION_BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[85%] rounded-xl px-3.5 py-2 text-sm leading-relaxed text-balance";

const PASSAGE_MARK: &str = "keycap-3d text-muted-foreground ms-1 inline-flex h-4 min-w-4 items-center justify-center rounded-[4px] px-1 align-[0.12em] text-[10px] leading-none font-medium tabular-nums";

const ROW: &str = "flex items-start gap-3 rounded-lg p-3 transition-colors duration-200";

const GLYPH: &str = "keycap-3d text-muted-foreground mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-md transition-opacity duration-200";

const ROW_CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-1 transition-opacity duration-200";

const MATCHED_WORD: &str = "bg-primary/15 text-foreground rounded-[3px] px-px";

const WORD_MS: u32 = 28;

const LOOP_AFTER_MS: f64 = 3000.0;

const QUESTION: &str = "Can Brightmoor change the pallet fee, and how much notice do we get?";

const PASSAGE_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PassageKind {
    Pdf,
    Email,
    Notes,
}

/// A passage the search found for the question.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RetrievedPassage {
    id: &'static str,
    kind: PassageKind,
    source: &'static str,
    /// Where in the source, in a few words: "PDF, clause 4.2".
    meta: &'static str,
    text: &'static str,
    /// How close the passage is to the question, from 0 to 1.
    score: f64,
}

/// A sentence of the answer. Without a passage, the sentence marks a gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AnswerSentence {
    id: &'static str,
    text: &'static str,
    passage_id: Option<&'static str>,
}

/// A word of the answer, with the number of its passage on the last word
/// of a sentence that rests on one.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AnswerWord {
    text: String,
    mark: Option<usize>,
}

/// A sentence the answer says while its passage is on, and the gap it
/// says instead when the passage is left out. Without a gap, the sentence
/// goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SentenceSpec {
    id: &'static str,
    text: &'static str,
    passage_id: &'static str,
    gap: Option<AnswerSentence>,
}

/// Which passages are on, in the order of `PASSAGES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PassageState {
    used: [bool; PASSAGE_COUNT],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PassageAction {
    Use {
        passage_id: &'static str,
        is_used: bool,
    },
    Hold,
}

const PASSAGES: [RetrievedPassage; PASSAGE_COUNT] = [
    RetrievedPassage {
        id: "fee",
        kind: PassageKind::Pdf,
        source: "Q3 supply contract",
        meta: "PDF, clause 4.2",
        text: "Brightmoor may change the flat pallet fee once per quarter. A new fee applies from the first day of the next quarter.",
        score: 0.91,
    },
    RetrievedPassage {
        id: "notice",
        kind: PassageKind::Pdf,
        source: "Q3 supply contract",
        meta: "PDF, clause 9.1",
        text: "Any change to a fee needs 60 days written notice to the buyer. Notice sent by email counts as written notice.",
        score: 0.86,
    },
    RetrievedPassage {
        id: "call",
        kind: PassageKind::Notes,
        source: "Account review call",
        meta: "Call notes, 20 Oct",
        text: "Dana said Brightmoor will not raise the pallet fee before the end of next year, but did not want to put it in writing.",
        score: 0.78,
    },
    RetrievedPassage {
        id: "email",
        kind: PassageKind::Email,
        source: "Email from Dana Reyes",
        meta: "Email, 14 Oct",
        text: "We can move your payment terms from 30 to 45 days. The pallet fee is not part of that change.",
        score: 0.64,
    },
    RetrievedPassage {
        id: "handbook",
        kind: PassageKind::Pdf,
        source: "Supplier handbook",
        meta: "PDF, section 3",
        text: "Fee changes announced by phone are not binding until confirmed in writing.",
        score: 0.52,
    },
];

const SENTENCES: [SentenceSpec; 5] = [
    SentenceSpec {
        id: "fee",
        passage_id: "fee",
        text: "Yes, Brightmoor can change the flat pallet fee once per quarter, from the first day of the next quarter.",
        gap: None,
    },
    SentenceSpec {
        id: "notice",
        passage_id: "notice",
        text: "It has to give you 60 days of written notice, and an email counts.",
        gap: Some(AnswerSentence {
            id: "notice-gap",
            text: "The passages left on do not say how much notice you get.",
            passage_id: None,
        }),
    },
    SentenceSpec {
        id: "call",
        passage_id: "call",
        text: "On a call in October, Dana said the fee would hold until the end of next year, but nothing is in writing.",
        gap: None,
    },
    SentenceSpec {
        id: "email",
        passage_id: "email",
        text: "Her October email changes the payment terms only, not the fee.",
        gap: None,
    },
    SentenceSpec {
        id: "handbook",
        passage_id: "handbook",
        text: "A promise made by phone is not binding until it is confirmed in writing.",
        gap: None,
    },
];

fn kind_icon_of(kind: PassageKind) -> AnyView {
    match kind {
        PassageKind::Pdf => view! { <FileTextIcon class="size-3.5" /> }.into_any(),
        PassageKind::Email => view! { <MailIcon class="size-3.5" /> }.into_any(),
        PassageKind::Notes => view! { <MessageSquareTextIcon class="size-3.5" /> }.into_any(),
    }
}

fn index_of(passage_id: &str) -> Option<usize> {
    PASSAGES.iter().position(|passage| passage.id == passage_id)
}

fn is_used_in(used: &[bool; PASSAGE_COUNT], passage_id: &str) -> bool {
    let Some(index) = index_of(passage_id) else {
        return false;
    };
    used[index]
}

fn used_count_of(used: &[bool; PASSAGE_COUNT]) -> usize {
    used.iter().filter(|is_used| **is_used).count()
}

fn score_style_of(score: f64) -> String {
    let share = score.clamp(0.0, 1.0);
    format!("transform:scaleX({share})")
}

fn content_tone_of(is_used: bool) -> &'static str {
    if is_used {
        return "opacity-100";
    }
    "opacity-55"
}

fn row_surface_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "bg-foreground/[0.07]";
    }
    "bg-foreground/[0.03] dark:bg-foreground/[0.05]"
}

fn mark_of(sentence: &AnswerSentence) -> Option<usize> {
    let passage_id = sentence.passage_id?;
    let index = index_of(passage_id)?;
    Some(index + 1)
}

fn word_of(text: String, is_last: bool, mark: Option<usize>) -> AnswerWord {
    if is_last {
        return AnswerWord { text, mark };
    }
    AnswerWord { text, mark: None }
}

fn answer_words_of(sentences: &[AnswerSentence]) -> Vec<AnswerWord> {
    let mut words = Vec::new();
    for sentence in sentences {
        let parts = words_of(sentence.text);
        let mark = mark_of(sentence);
        let last_index = parts.len().saturating_sub(1);
        for (index, part) in parts.into_iter().enumerate() {
            let is_last = index == last_index;
            words.push(word_of(part, is_last, mark));
        }
    }
    words
}

fn answer_key_of(sentences: &[AnswerSentence]) -> String {
    let ids: Vec<&str> = sentences.iter().map(|sentence| sentence.id).collect();
    ids.join(" ")
}

fn initial() -> PassageState {
    PassageState {
        used: [true; PASSAGE_COUNT],
    }
}

fn resting() -> PassageState {
    let mut state = initial();
    if let Some(index) = index_of("notice") {
        state.used[index] = false;
    }
    state
}

fn reducer(state: &PassageState, action: &PassageAction) -> PassageState {
    let PassageAction::Use {
        passage_id,
        is_used,
    } = *action
    else {
        return *state;
    };
    let mut next = *state;
    if let Some(index) = index_of(passage_id) {
        next.used[index] = is_used;
    }
    next
}

fn script() -> Vec<SessionStep<PassageState, PassageAction>> {
    vec![
        SessionStep::new(
            4800.0,
            PassageAction::Use {
                passage_id: "notice",
                is_used: false,
            },
        )
        .by(StepBy::Demo)
        .press("notice"),
        SessionStep::new(
            4200.0,
            PassageAction::Use {
                passage_id: "notice",
                is_used: true,
            },
        )
        .by(StepBy::Demo)
        .press("notice"),
        SessionStep::new(4200.0, PassageAction::Hold),
    ]
}

fn sentence_of(spec: &SentenceSpec, is_used: bool) -> Option<AnswerSentence> {
    if is_used {
        let sentence = AnswerSentence {
            id: spec.id,
            text: spec.text,
            passage_id: Some(spec.passage_id),
        };
        return Some(sentence);
    }
    spec.gap
}

fn answer_of(state: &PassageState) -> Vec<AnswerSentence> {
    let mut sentences = Vec::new();
    for spec in &SENTENCES {
        let is_used = is_used_in(&state.used, spec.passage_id);
        if let Some(sentence) = sentence_of(spec, is_used) {
            sentences.push(sentence);
        }
    }
    sentences
}

fn announcement_of(used: &[bool; PASSAGE_COUNT]) -> String {
    let used_count = used_count_of(used);
    format!("The answer rests on {used_count} of {PASSAGE_COUNT} passages")
}

/// The space before the word at `index`, as a text only when there is
/// one: Leptos writes an empty text as a space on the server.
fn space_before(index: usize) -> Option<&'static str> {
    let space = leading_space_of(index);
    if space.is_empty() {
        return None;
    }
    Some(space)
}

/// The number of the passage a sentence rests on, after its last word.
#[component]
fn PassageMark(number: usize) -> impl IntoView {
    let spoken = format!(" (passage {number})");
    view! {
        <span aria-hidden="true" class=PASSAGE_MARK>
            {number}
        </span>
        <span class="sr-only">{spoken}</span>
    }
}

/// One word of the answer, faint until it arrives, with the caret after it
/// when it is the last one that arrived.
fn answer_word(
    index: usize,
    word: AnswerWord,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> impl IntoView {
    let ink = move || {
        let is_shown = index < shown.get();
        ink_class_of(is_streaming.get(), is_shown)
    };
    let has_caret = move || {
        let is_last_shown = index + 1 == shown.get();
        is_streaming.get() && is_last_shown
    };
    let mark = word
        .mark
        .map(|number| view! { <PassageMark number=number /> });
    view! {
        {space_before(index)}
        <span {..custom_attribute("class", ink)}>
            {word.text} <Show when=has_caret>
                <StreamCaret />
            </Show> {mark}
        </span>
    }
}

/// The answer's words, arriving one after the other. It mounts again for
/// each new answer, so its words arrive from the first one every time.
#[component]
fn AnswerBody(words: Vec<AnswerWord>, is_active: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let total = words.len();
    let count = use_revealed_count(Signal::stored(total), is_active, Signal::stored(WORD_MS), 1);
    let is_streaming = Signal::derive(move || {
        let has_more_words = count.get() < total;
        has_more_words && !should_reduce_motion.get()
    });
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let spans = words
        .into_iter()
        .enumerate()
        .map(|(index, word)| answer_word(index, word, shown, is_streaming))
        .collect_view();
    view! { <p class="text-sm leading-relaxed">{spans}</p> }
}

/// A passage the search found, its words that match the question marked,
/// with a switch that leaves it out of the answer.
#[component]
fn PassageRow(
    passage: RetrievedPassage,
    number: usize,
    pieces: Vec<PassagePiece>,
    #[prop(into)] is_used: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_change: Callback<(&'static str, bool)>,
) -> impl IntoView {
    let tone = move || content_tone_of(is_used.get());
    let row_classes = move || cn(&[ROW, row_surface_of(is_pressed.get())]);
    let glyph_classes = move || cn(&[GLYPH, tone()]);
    let content_classes = move || cn(&[ROW_CONTENT, tone()]);
    let score_style = score_style_of(passage.score);
    let score = format!("{:.2}", passage.score);
    let switch_label = format!("Use {}, {}", passage.source, passage.meta);
    let change = Callback::new(move |checked: bool| on_change.run((passage.id, checked)));
    let runs = pieces
        .into_iter()
        .map(|piece| {
            if piece.is_match {
                return view! { <mark class=MATCHED_WORD>{piece.text}</mark> }.into_any();
            }
            view! { <span>{piece.text}</span> }.into_any()
        })
        .collect_view();
    view! {
        <li class=row_classes>
            <span class=glyph_classes>{kind_icon_of(passage.kind)}</span>
            <div class=content_classes>
                <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                    <span class="text-muted-foreground text-xs tabular-nums">{number}</span>
                    <span class="min-w-0 truncate text-[13px] font-medium">{passage.source}</span>
                    <span class="text-muted-foreground min-w-0 truncate text-xs">
                        {passage.meta}
                    </span>
                    <span class="ms-auto flex shrink-0 items-center gap-1.5">
                        <span
                            aria-hidden="true"
                            class="bg-foreground/10 h-1 w-12 overflow-hidden rounded-full"
                        >
                            <span
                                style=score_style
                                class="bg-primary block h-full w-full origin-left rounded-full"
                            />
                        </span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            <span class="sr-only">"Similarity "</span>
                            {score}
                        </span>
                    </span>
                </div>
                <p class="line-clamp-3 text-[13px] leading-relaxed">{runs}</p>
            </div>
            <Switch
                checked=is_used
                attr:aria-label=switch_label
                on_checked_change=change
                class="mt-0.5"
            />
        </li>
    }
}

/// The question, the passages found for it with a switch each, and the
/// answer written from the passages that are on. The answer is written
/// again whenever it changes.
#[component]
fn PassageAnswer(
    used: Signal<[bool; PASSAGE_COUNT]>,
    answer: Signal<Vec<AnswerSentence>>,
    on_passage_change: Callback<(&'static str, bool)>,
    /// False off screen: the answer holds where it is.
    is_active: Signal<bool>,
    /// The passage whose row a demonstration holds down.
    pressed_passage_id: Signal<Option<&'static str>>,
    class: &'static str,
) -> impl IntoView {
    let keys = key_words_of(QUESTION);
    let used_count = Signal::derive(move || {
        let current = used.get();
        used_count_of(&current) as f64
    });
    let passages_used = format!(" of {PASSAGE_COUNT} used");
    let written_noun = move || {
        let current = used.get();
        let count = used_count_of(&current);
        let noun = noun_of(count, "passage", None);
        format!(" {noun}")
    };
    let answer_key = Memo::new(move |_| answer.with(|sentences| answer_key_of(sentences)));
    let body = move || {
        answer_key.track();
        let words = answer.with_untracked(|sentences| answer_words_of(sentences));
        view! { <AnswerBody words=words is_active=is_active /> }
    };
    let rows = PASSAGES
        .into_iter()
        .enumerate()
        .map(|(index, passage)| {
            let pieces = passage_pieces_of(passage.text, &keys);
            let number = index + 1;
            let is_used = Signal::derive(move || used.get()[index]);
            let is_pressed = Signal::derive(move || pressed_passage_id.get() == Some(passage.id));
            view! {
                <PassageRow
                    passage=passage
                    number=number
                    pieces=pieces
                    is_used=is_used
                    is_pressed=is_pressed
                    on_change=on_passage_change
                />
            }
        })
        .collect_view();
    let classes = cn(&["flex flex-col gap-4", class]);
    view! {
        <div class=classes>
            <div class="flex justify-end">
                <p class=QUESTION_BUBBLE>{QUESTION}</p>
            </div>
            <section aria-label="Retrieved passages" class="flex flex-col gap-2">
                <h3 class="text-muted-foreground flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5 px-1 text-xs">
                    <span>"Passages the answer is built from"</span>
                    <span class="tabular-nums">
                        <MotionNumber value=used_count />
                        {passages_used}
                    </span>
                </h3>
                <ul class="flex flex-col gap-1.5">{rows}</ul>
            </section>
            <div class="flex items-start gap-2.5">
                <LabTile lab=LabId::Anthropic class="mt-0.5" />
                <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                    <p class="text-muted-foreground text-xs">
                        "Written from " <MotionNumber value=used_count /> {written_noun}
                    </p>
                    <AnimatedSize>{body}</AnimatedSize>
                </div>
            </div>
        </div>
    }
}

/// Retrieval you can steer: each passage found for the question has a
/// switch, and the answer is written again from the passages left on,
/// marking the gap a missing passage leaves.
#[component]
pub fn Answer07() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let act = session.act;
    let restart = session.restart;
    let used = Signal::derive(move || state.with(|current| current.used));
    let answer = Signal::derive(move || state.with(answer_of));
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let announcement = Signal::derive(move || {
        let message = announcement_of(&used.get());
        spoken_unless(is_autoplaying.get(), &message).to_string()
    });
    let change_passage = Callback::new(move |(passage_id, is_used): (&'static str, bool)| {
        act.run(PassageAction::Use {
            passage_id,
            is_used,
        });
    });
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class=ROOT>
            <ClockGate is_active=session.is_in_view>
                <PassageAnswer
                    used=used
                    answer=answer
                    on_passage_change=change_passage
                    is_active=session.is_in_view
                    pressed_passage_id=session.pressed
                    class=CARD
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=move |()| restart.run(()) />
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}
