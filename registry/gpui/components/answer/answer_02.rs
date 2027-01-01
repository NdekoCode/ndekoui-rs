use std::collections::HashSet;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FileTextIcon, MailIcon, MessageSquareTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::words::{count_of, leading_space_of, noun_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::live_region::LiveRegion;

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::passage_words::{PassagePiece, bare_word_of, space_runs_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(44.0))
        .flex_col()
        .gap_4()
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

fn segment_look() -> Look {
    Look::new().h_1p5().flex_1().rounded_full().transition(
        Moves::OPACITY | Moves::MOVE,
        200,
        Curve::OutStrong,
    )
}

fn mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .relative()
        .ml_1()
        .flex()
        .h_4()
        .min_w_4()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn mark_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .rounded_inherit()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn source_card_look() -> Look {
    Look::new().rounded(theme().radius_xl).p_3().transition(
        Moves::COLORS | Moves::SHADOW | Moves::MOVE,
        200,
        Curve::OutStrong,
    )
}

fn sentence_tint_look() -> Look {
    Look::new()
        .rounded(px(4.0))
        .px_0p5()
        .transition(Moves::COLORS, 200, Curve::OutStrong)
}

fn shared_word_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .rounded(px(3.0))
        .px_px()
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GroundingSource {
    id: &'static str,
    kind: SourceKind,
    title: &'static str,
    meta: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Citation {
    source_id: &'static str,
    passage: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GroundedSentence {
    id: &'static str,
    text: &'static str,
    citation: Option<Citation>,
}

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

fn kind_icon_of(kind: SourceKind) -> AnyElement {
    match kind {
        SourceKind::Pdf => FileTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        SourceKind::Email => MailIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        SourceKind::Notes => MessageSquareTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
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

fn tint_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().bg(theme().primary.opacity(0.12));
    }
    Look::new().bg(transparent_black())
}

fn mark_tone_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn overlay_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn segment_tone_of(is_lit: bool, has_active: bool) -> Look {
    if is_lit {
        return Look::new().opacity(1.0).scale_y(1.5);
    }
    if has_active {
        return Look::new().opacity(0.45);
    }
    Look::new().opacity(1.0)
}

fn segment_style_of(sentence: &GroundedSentence) -> Option<Look> {
    if is_backed(sentence) {
        return None;
    }
    Some(Look::new().hatch(hatch_of(theme().muted_foreground, 55.0)))
}

fn segment_fill_of(sentence: &GroundedSentence) -> Look {
    if is_backed(sentence) {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.06))
}

fn segment_look_of(sentence: &GroundedSentence, active_id: Option<&'static str>) -> Look {
    let is_lit = active_id == Some(sentence.id);
    let has_active = active_id.is_some();
    let fill = segment_fill_of(sentence);
    let tone = segment_tone_of(is_lit, has_active);
    cn([segment_look(), fill, tone])
}

fn unbacked_look() -> Look {
    Look::new()
        .underline()
        .text_decoration_color(theme().muted_foreground.opacity(0.7))
        .text_decoration_1()
}

fn tint_look_of(active_id: Option<&'static str>, sentence_id: &'static str) -> Look {
    let is_lit = active_id == Some(sentence_id);
    cn([sentence_tint_look(), tint_of(is_lit)])
}

fn source_surface_of(is_raised: bool) -> Look {
    if is_raised {
        return Look::new().surface_raised().translate_y(rems(-0.125));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .translate_y(px(0.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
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

struct BackingLine {
    key: Key,
    active_id: Option<&'static str>,
}

component!(BackingLine);

impl BackingLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: None,
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = Some(active_id);
        self
    }
}

impl RenderOnce for BackingLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { active_id, .. } = self;

        let backed_count = backed_count_of() as f64;
        let words = backing_words_of(SENTENCES.len());
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        MotionNumber::new()
                            .look(Look::new().text_color(theme().foreground))
                            .value(backed_count),
                    )
                    .child(words),
            )
            .child(
                div()
                    .look(Look::new().flex().h_2().items_center().gap_1())
                    .data("aria-hidden", true)
                    .children(SENTENCES.into_iter().map(|sentence| {
                        div().id(sentence.id).look(cn([
                            segment_style_of(&sentence).unwrap_or_default(),
                            segment_look_of(&sentence, active_id),
                        ]))
                    })),
            )
    }
}

#[allow(dead_code)]
struct GroundingMark {
    key: Key,
    number: usize,
    source: GroundingSource,
    is_lit: bool,
    card_id: String,
    on_enter: EventHandler<()>,
    on_leave: EventHandler<()>,
    on_toggle: EventHandler<()>,
}

component!(GroundingMark);

#[allow(dead_code)]
impl GroundingMark {
    #[track_caller]
    pub fn new(source: GroundingSource) -> Self {
        Self {
            key: Key::here(),
            number: 0,
            source,
            is_lit: false,
            card_id: String::new(),
            on_enter: Callback::new(|_| {}),
            on_leave: Callback::new(|_| {}),
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn card_id(mut self, card_id: impl Into<String>) -> Self {
        self.card_id = card_id.into();
        self
    }

    pub fn on_enter(mut self, on_enter: impl Fn(()) + 'static) -> Self {
        self.on_enter = Callback::new(on_enter);
        self
    }

    pub fn on_leave(mut self, on_leave: impl Fn(()) + 'static) -> Self {
        self.on_leave = Callback::new(on_leave);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for GroundingMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            number,
            source,
            is_lit,
            on_enter,
            on_leave,
            on_toggle,
            ..
        } = self;

        let label = format!("Source {number}: {}", source.title);
        let looks = cn([mark_look(), mark_tone_of(is_lit)]);
        let overlay_looks = cn([mark_overlay_look(), overlay_of(is_lit)]);
        html::button()
            .look(looks)
            .aria_label(label)
            .aria_expanded(is_lit)
            .on_pointer_enter({
                let on_enter = on_enter.clone();
                move |_| on_enter.call(())
            })
            .on_pointer_leave({
                let on_leave = on_leave.clone();
                move |_| on_leave.call(())
            })
            .on_focus(move |_| on_enter.call(()))
            .on_blur(move |_| on_leave.call(()))
            .on_click(move |_| on_toggle.call(()))
            .child(div().look(overlay_looks).data("aria-hidden", true))
            .child(div().look(Look::new().relative()).child(number.to_string()))
    }
}

struct Passage {
    key: Key,
    shown: ShownPassage,
}

component!(Passage);

impl Passage {
    #[track_caller]
    pub fn new(shown: ShownPassage) -> Self {
        Self {
            key: Key::here(),
            shown,
        }
    }
}

impl RenderOnce for Passage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shown, .. } = self;

        let pieces = shared_pieces_of(shown.passage, shown.sentence);
        let shared_count = shared_count_of(&pieces);
        let word_count = count_of(shared_count, "word", None);
        let shared_line = format!("{word_count} shared with the sentence");
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().foreground.opacity(0.1))
                            .text_color(theme().foreground.opacity(0.85))
                            .border_l_2()
                            .pl_3()
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child("")
                    .children(pieces.into_iter().map(|piece| {
                        let mut look = Look::new();
                        if piece.is_match {
                            look = shared_word_look();
                        }
                        div().look(look).child(piece.text.clone())
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(shared_line),
            )
    }
}

#[allow(dead_code)]
struct SourceCard {
    key: Key,
    source: GroundingSource,
    number: usize,
    card_id: String,
    active_sentence: Option<GroundedSentence>,
}

component!(SourceCard);

#[allow(dead_code)]
impl SourceCard {
    #[track_caller]
    pub fn new(source: GroundingSource) -> Self {
        Self {
            key: Key::here(),
            source,
            number: 0,
            card_id: String::new(),
            active_sentence: None,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn card_id(mut self, card_id: impl Into<String>) -> Self {
        self.card_id = card_id.into();
        self
    }

    pub fn active_sentence(mut self, active_sentence: GroundedSentence) -> Self {
        self.active_sentence = Some(active_sentence);
        self
    }
}

impl RenderOnce for SourceCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            number,
            active_sentence,
            ..
        } = self;

        let shown = shown_passage_of(&source, active_sentence);
        let is_raised = shown.is_some();
        let looks = cn([source_card_look(), source_surface_of(is_raised)]);
        div().look(looks).child(
            AnimatedSize::new().child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_6()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(kind_icon_of(source.kind)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(source.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(source.meta),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .h_4()
                                            .min_w_4()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(4.0))
                                            .px_1()
                                            .text_size(px(10.0))
                                            .tabular(),
                                    )
                                    .child(number.to_string()),
                            ),
                    )
                    .when_some(shown, |parent, shown| parent.child(Passage::new(shown))),
            ),
        )
    }
}

struct GroundedAnswer {
    key: Key,
    look: Look,
}

component!(GroundedAnswer);

impl GroundedAnswer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for GroundedAnswer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let hovered_id = use_signal(window, cx, || None::<&'static str>);
        let pinned_id = use_signal(window, cx, || None::<&'static str>);
        let base_id = use_id(window, cx);
        let hovered = hovered_id();
        let pinned = pinned_id();
        let active_id = hovered.or(pinned);
        let active_sentence = sentence_of(active_id);
        let announcement = announcement_of(active_sentence);
        let unpin_on_escape = {
            let pinned_id = pinned_id.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let has_pin = pinned_id.peek().is_some();
                if is_escape && has_pin {
                    prevent_default();
                    pinned_id.set(None);
                }
            }
        };
        let looks = cn([Look::new().container(), look]);
        html::tag()
            .look(looks)
            .on_key_down(unpin_on_escape)
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_4()
                            .at_container(
                                px(576.0),
                                |look| {
                                    look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])
                                },
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                BackingLine::new()
                                    .when_some(
                                        active_id,
                                        |parent, active_id| parent.active_id(active_id),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_sm().line_height(rems(1.75)))
                                    .children(
                                        SENTENCES
                                            .into_iter()
                                            .enumerate()
                                            .flat_map(|(index, sentence)| {
                                                if let Some(citation) = sentence.citation {
                                                    return Roots::new()
                                                        .child(leading_space_of(index))
                                                        .children(html::words(
                                                            sentence.text,
                                                            tint_look_of(active_id, sentence.id),
                                                        ))
                                                        .when_some(
                                                            source_of(citation.source_id),
                                                            |parent, source| {
                                                                parent
                                                                    .child(
                                                                        GroundingMark::new(source)
                                                                            .key(sentence.id)
                                                                            .number(source_number_of(citation.source_id))
                                                                            .is_lit(active_id == Some(sentence.id))
                                                                            .card_id(card_id_of(&base_id, source.id))
                                                                            .on_enter({
                                                                                let hovered_id = hovered_id.clone();
                                                                                let sentence = sentence.clone();
                                                                                move |()| hovered_id.set(Some(sentence.id))
                                                                            })
                                                                            .on_leave({
                                                                                let hovered_id = hovered_id.clone();
                                                                                let sentence = sentence.clone();
                                                                                move |()| {
                                                                                    let current = *hovered_id.peek();
                                                                                    hovered_id.set(unpinned_of(current, sentence.id));
                                                                                }
                                                                            })
                                                                            .on_toggle({
                                                                                let pinned_id = pinned_id.clone();
                                                                                move |()| {
                                                                                    let current = *pinned_id.peek();
                                                                                    pinned_id.set(toggled_pin_of(current, sentence.id));
                                                                                }
                                                                            }),
                                                                    )
                                                            },
                                                        )
                                                        ;
                                                }
                                                Roots::new()
                                                    .child(leading_space_of(index))
                                                    .children(html::words(
                                                        sentence.text,
                                                        unbacked_look(),
                                                    ))
                                                    .child(
                                                        div()
                                                            .look(Look::new().sr_only())
                                                            .child(" (no source backs this)"),
                                                    )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "Point at or focus a mark to see its passage. A click keeps it open, Escape lets it go.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2().self_start())
                            .role(Role::List)
                            .aria_label("Sources")
                            .children(
                                SOURCES
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, source)| {
                                        SourceCard::new(source)
                                            .key(source.id)
                                            .number(index + 1)
                                            .card_id(card_id_of(&base_id, source.id))
                                            .when_some(
                                                active_sentence,
                                                |parent, active_sentence| {
                                                    parent.active_sentence(active_sentence)
                                                },
                                            )
                                    }),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
    }
}

pub struct Answer02 {
    key: Key,
}

component!(Answer02);
ndekoui_gpui::default_new!(Answer02);

#[allow(dead_code)]
impl Answer02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(card_look())
            .child(
                div()
                    .look(Look::new().flex().justify_end())
                    .child(div().look(question_bubble_look()).child(QUESTION)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(LabTile::new(LabId::Anthropic).look(Look::new().mt_0p5()))
                    .child(GroundedAnswer::new().look(Look::new().min_w_0().flex_1())),
            )
    }
}
