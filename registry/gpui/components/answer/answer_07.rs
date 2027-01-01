use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, MailIcon, MessageSquareTextIcon};
use ndekoui_gpui::prelude::*;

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
use super::parts::passage_words::{key_words_of, passage_pieces_of};

fn root_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(46.0))
        .w_full()
        .max_w(rems(44.0))
        .flex_col()
        .gap_2()
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn question_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .max_w(relative(0.85))
        .rounded(theme().radius_xl)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
        .balance()
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn passage_mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .ml_1()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn glyph_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .mt_0p5()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn row_content_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap_1()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn matched_word_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .rounded(px(3.0))
        .px_px()
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
struct RetrievedPassage {
    id: &'static str,
    kind: PassageKind,
    source: &'static str,
    meta: &'static str,
    text: &'static str,
    score: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AnswerSentence {
    id: &'static str,
    text: &'static str,
    passage_id: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AnswerWord {
    text: String,
    mark: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SentenceSpec {
    id: &'static str,
    text: &'static str,
    passage_id: &'static str,
    gap: Option<AnswerSentence>,
}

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

fn kind_icon_of(kind: PassageKind) -> AnyElement {
    match kind {
        PassageKind::Pdf => FileTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        PassageKind::Email => MailIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        PassageKind::Notes => MessageSquareTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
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

fn score_style_of(score: f64) -> Look {
    let share = score.clamp(0.0, 1.0);
    Look::new().scale_x(share as f32)
}

fn content_tone_of(is_used: bool) -> Look {
    if is_used {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.55)
}

fn row_surface_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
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

fn ink_at(index: usize, shown: usize, is_streaming: bool) -> Option<Look> {
    let is_shown = index < shown;
    ink_class_of(is_streaming, is_shown)
}

fn has_caret_at(index: usize, shown: usize, is_streaming: bool) -> bool {
    let is_last_shown = index + 1 == shown;
    is_streaming && is_last_shown
}

struct PassageMark {
    key: Key,
    number: usize,
}

roots!(PassageMark);

impl PassageMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            number: 0,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderRoots for PassageMark {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { number, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(passage_mark_look())
                    .data("aria-hidden", true)
                    .child(number.to_string()),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!(" (passage {number})")),
            )
    }
}

struct AnswerBody {
    key: Key,
    words: Vec<AnswerWord>,
    is_active: bool,
}

component!(AnswerBody);

impl AnswerBody {
    #[track_caller]
    pub fn new(words: Vec<AnswerWord>) -> Self {
        Self {
            key: Key::here(),
            words,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for AnswerBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            words, is_active, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let total = words.len();
        let count = use_revealed_count(window, cx, total, is_active, WORD_MS, 1);
        let has_more_words = count < total;
        let is_streaming = has_more_words && !should_reduce_motion();
        let shown = shown_count_of(is_streaming, count, total);
        div()
            .look(Look::new().text_sm().line_height(relative(1.625)))
            .children(words.iter().enumerate().flat_map(|(index, word)| {
                Roots::new().child(leading_space_of(index)).child(
                    div()
                        .id(index)
                        .look(ink_at(index, shown, is_streaming).unwrap_or_default())
                        .child(word.text.clone())
                        .when(has_caret_at(index, shown, is_streaming), |parent| {
                            parent.child(StreamCaret::new())
                        })
                        .when_some(word.mark, |parent, number| {
                            parent.children(PassageMark::new().number(number).roots(window, cx))
                        }),
                )
            }))
    }
}

struct PassageRow {
    key: Key,
    passage: RetrievedPassage,
    number: usize,
    is_used: bool,
    is_pressed: bool,
    on_change: EventHandler<(&'static str, bool)>,
}

component!(PassageRow);

impl PassageRow {
    #[track_caller]
    pub fn new(passage: RetrievedPassage) -> Self {
        Self {
            key: Key::here(),
            passage,
            number: 0,
            is_used: false,
            is_pressed: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_used(mut self, is_used: bool) -> Self {
        self.is_used = is_used;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn((&'static str, bool)) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for PassageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            passage,
            number,
            is_used,
            is_pressed,
            on_change,
            ..
        } = self;

        let keys = key_words_of(QUESTION);
        let pieces = passage_pieces_of(passage.text, &keys);
        let tone = content_tone_of(is_used);
        let row_looks = cn([row_look(), row_surface_of(is_pressed)]);
        let glyph_looks = cn([glyph_look(), tone.clone()]);
        let content_looks = cn([row_content_look(), tone]);
        let score_style = score_style_of(passage.score);
        let score = format!("{:.2}", passage.score);
        let switch_label = format!("Use {}, {}", passage.source, passage.meta);
        let change = {
            let passage = passage.clone();
            move |checked: bool| on_change.call((passage.id, checked))
        };
        div()
            .look(row_looks)
            .child(div().look(glyph_looks).child(kind_icon_of(passage.kind)))
            .child(
                div()
                    .look(content_looks)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(number.to_string()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(passage.source),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(passage.meta),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .ml_auto()
                                            .flex()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_1p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.1))
                                                    .h_1()
                                                    .w_12()
                                                    .overflow_hidden()
                                                    .rounded_full(),
                                            )
                                            .data("aria-hidden", true)
                                            .child(
                                                div().look(cn([
                                                    score_style,
                                                    Look::new()
                                                        .bg(theme().primary)
                                                        .block()
                                                        .h_full()
                                                        .w_full()
                                                        .origin(0.0, 0.5)
                                                        .rounded_full(),
                                                ])),
                                            ),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only())
                                                    .child("Similarity "),
                                            )
                                            .child(score),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .line_clamp(3)
                                    .text_size(px(13.0))
                                    .line_height(relative(1.625)),
                            )
                            .children(pieces.into_iter().map(|piece| {
                                let text = SharedString::from(piece.text);
                                if piece.is_match {
                                    return div()
                                        .look(matched_word_look())
                                        .child(text)
                                        .into_any_element();
                                }
                                text.into_any_element()
                            })),
                    ),
            )
            .child(
                Switch::new()
                    .look(Look::new().mt_0p5())
                    .checked(is_used)
                    .aria_label(switch_label)
                    .on_checked_change(change),
            )
    }
}

struct PassageAnswer {
    key: Key,
    used: [bool; PASSAGE_COUNT],
    answer: Vec<AnswerSentence>,
    on_passage_change: EventHandler<(&'static str, bool)>,
    is_active: bool,
    pressed_passage_id: Option<&'static str>,
    look: Look,
}

component!(PassageAnswer);

impl PassageAnswer {
    #[track_caller]
    pub fn new(used: [bool; PASSAGE_COUNT], answer: Vec<AnswerSentence>) -> Self {
        Self {
            key: Key::here(),
            used,
            answer,
            on_passage_change: Callback::new(|_| {}),
            is_active: false,
            pressed_passage_id: None,
            look: Look::new(),
        }
    }

    pub fn on_passage_change(
        mut self,
        on_passage_change: impl Fn((&'static str, bool)) + 'static,
    ) -> Self {
        self.on_passage_change = Callback::new(on_passage_change);
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn pressed_passage_id(mut self, pressed_passage_id: &'static str) -> Self {
        self.pressed_passage_id = Some(pressed_passage_id);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PassageAnswer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            used,
            answer,
            on_passage_change,
            is_active,
            pressed_passage_id,
            look,
            ..
        } = self;

        let used_count = used_count_of(&used);
        let used_value = used_count as f64;
        let noun = noun_of(used_count, "passage", None);
        let answer_key = answer_key_of(&answer);
        let words = answer_words_of(&answer);
        let answers = std::iter::once((answer_key, words));
        let looks = cn([Look::new().flex().flex_col().gap_4(), look]);
        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().justify_end())
                    .child(div().look(question_bubble_look()).child(QUESTION)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::Region)
                    .aria_label("Retrieved passages")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_wrap()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_x_3()
                                    .gap_y_0p5()
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().child("Passages the answer is built from"))
                            .child(
                                html::inline()
                                    .look(Look::new().tabular())
                                    .child(MotionNumber::new().value(used_value))
                                    .child(format!(" of {PASSAGE_COUNT} used")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .role(Role::List)
                            .children(PASSAGES.into_iter().enumerate().map(|(index, passage)| {
                                PassageRow::new(passage)
                                    .key(passage.id)
                                    .number(index + 1)
                                    .is_used(used[index])
                                    .is_pressed(pressed_passage_id == Some(passage.id))
                                    .on_change({
                                        let on_passage_change = on_passage_change.clone();
                                        move |event| on_passage_change.call(event)
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(LabTile::new(LabId::Anthropic).look(Look::new().mt_0p5()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Written from ")
                                    .child(MotionNumber::new().value(used_value))
                                    .child(format!(" {noun}")),
                            )
                            .child(AnimatedSize::new().children(answers.map(|(key, words)| {
                                AnswerBody::new(words).key(key).is_active(is_active)
                            }))),
                    ),
            )
    }
}

pub struct Answer07 {
    key: Key,
}

component!(Answer07);
ndekoui_gpui::default_new!(Answer07);

#[allow(dead_code)]
impl Answer07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
        let session = use_session(window, cx, config);
        let is_in_view = use_memo(window, cx, {
            let session = session.clone();
            move || session.is_in_view()
        });
        let kept = use_kept_height(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_finished = session.is_finished();
        let answer = answer_of(&state);
        let can_replay = is_finished && !is_autoplaying;
        let message = announcement_of(&state.used);
        let announcement = spoken_unless(is_autoplaying, &message).to_string();
        let change_passage = {
            let session = session.clone();
            move |(passage_id, is_used): (&'static str, bool)| {
                session.act(PassageAction::Use {
                    passage_id,
                    is_used,
                });
            }
        };
        div()
            .look(cn([Look::new().min_h(kept.min_height()), root_look()]))
            .child(
                ClockGate::new().is_active(is_in_view()).child(
                    PassageAnswer::new(state.used, answer)
                        .look(card_look())
                        .on_passage_change(change_passage)
                        .is_active(is_in_view())
                        .when_some(session.pressed(), |parent, pressed_passage_id| {
                            parent.pressed_passage_id(pressed_passage_id)
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |()| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(announcement))
            .child(session.probe())
            .child(kept.probe())
    }
}
