use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::focus_on;

use super::parts::diff::{Kind, Piece, word_pieces};
use super::parts::looks::{card_look, head_look};

const OLD_TEXT: &str = "Our rye loaf is baked every night with flour from the mill at Windmill Yard. It keeps for three days in a paper bag. Ask at the counter if you want it sliced, we do it for free.";

const NEW_TEXT: &str = "Our rye loaf is baked every night with whole flour from the mill at Mill Bridge. It keeps for five days in a cloth bag. Ask at the counter if you want it sliced.";

fn mark_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .px_0p5()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("lit", |look| {
            look.ring(px(2.0), theme().primary.opacity(0.6))
        })
}

fn removed_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.15))
        .text_color(theme().destructive_ink)
        .line_through()
        .text_decoration_1()
}

fn added_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.2))
        .text_color(theme().success_foreground)
        .text_decoration_none()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Waiting,
    Taken,
    Refused,
}

#[derive(Clone, Debug, PartialEq)]
struct Chunk {
    index: usize,
    same: String,
    removed: String,
    added: String,
}

impl Chunk {
    fn is_change(&self) -> bool {
        self.same.is_empty()
    }

    fn result(&self, answer: Answer) -> String {
        if !self.is_change() {
            return self.same.clone();
        }
        if answer == Answer::Taken {
            return self.added.clone();
        }
        self.removed.clone()
    }
}

fn empty_chunk(index: usize) -> Chunk {
    Chunk {
        index,
        same: String::new(),
        removed: String::new(),
        added: String::new(),
    }
}

fn needs_new_chunk(last: Option<&Chunk>, piece: &Piece) -> bool {
    let is_same = piece.kind == Kind::Same;
    last.is_none_or(|chunk| chunk.is_change() == is_same)
}

fn chunks_between(old: &str, new: &str) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let pieces = joined_spaces(word_pieces(old, new));
    for piece in pieces {
        if needs_new_chunk(chunks.last(), &piece) {
            chunks.push(empty_chunk(chunks.len()));
        }
        let Some(chunk) = chunks.last_mut() else {
            continue;
        };
        match piece.kind {
            Kind::Same => chunk.same.push_str(&piece.text),
            Kind::Removed => chunk.removed.push_str(&piece.text),
            Kind::Added => chunk.added.push_str(&piece.text),
        }
    }
    chunks
}

fn joined_spaces(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut joined = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let is_space = piece.kind == Kind::Same && piece.text.trim().is_empty();
        let is_change_at = |place: Option<usize>| {
            let near = place.and_then(|place| pieces.get(place));
            near.is_some_and(|near| near.kind != Kind::Same)
        };
        let is_between = is_change_at(index.checked_sub(1)) && is_change_at(Some(index + 1));
        if !(is_space && is_between) {
            joined.push(piece.clone());
            continue;
        }
        for kind in [Kind::Removed, Kind::Added] {
            joined.push(Piece {
                kind,
                text: piece.text.clone(),
            });
        }
    }
    joined
}

#[derive(Clone, Debug, PartialEq)]
struct Review {
    chunks: Vec<Chunk>,
    answers: Vec<Answer>,
    lit: Option<usize>,
}

impl Review {
    fn new() -> Self {
        let chunks = chunks_between(OLD_TEXT, NEW_TEXT);
        let answers = vec![Answer::Waiting; chunks.len()];
        let mut review = Self {
            chunks,
            answers,
            lit: None,
        };
        review.lit = review.next_waiting();
        review
    }

    fn changes(&self) -> Vec<usize> {
        let changes = self.chunks.iter().filter(|chunk| chunk.is_change());
        changes.map(|chunk| chunk.index).collect()
    }

    fn next_waiting(&self) -> Option<usize> {
        let mut changes = self.changes().into_iter();
        changes.find(|index| self.answers[*index] == Answer::Waiting)
    }

    fn waiting_count(&self) -> usize {
        let changes = self.changes().into_iter();
        changes
            .filter(|index| self.answers[*index] == Answer::Waiting)
            .count()
    }

    fn answer(&mut self, answer: Answer) {
        if let Some(lit) = self.lit {
            self.answers[lit] = answer;
        }
        self.lit = self.next_waiting();
    }

    fn answer_all(&mut self, answer: Answer) {
        for index in self.changes() {
            if self.answers[index] == Answer::Waiting {
                self.answers[index] = answer;
            }
        }
        self.lit = None;
    }

    fn reopen(&mut self, index: usize) {
        self.answers[index] = Answer::Waiting;
        self.lit = Some(index);
    }

    fn is_waiting(&self, index: usize) -> bool {
        self.answers[index] == Answer::Waiting
    }

    fn text_of(&self, index: usize) -> String {
        self.chunks[index].result(self.answers[index])
    }

    fn result(&self) -> String {
        let indexes = 0..self.chunks.len();
        indexes.map(|index| self.text_of(index)).collect()
    }

    fn press(&mut self, key: &str) -> bool {
        match key {
            "y" | "Y" => self.answer(Answer::Taken),
            "n" | "N" => self.answer(Answer::Refused),
            _ => return false,
        }
        true
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn left_text_of(count: usize) -> String {
    match count {
        0 => "Every change has an answer".to_string(),
        count => format!("{} to answer", count_of(count, "change", None)),
    }
}

fn change_label_of(chunk: &Chunk) -> String {
    let removed = chunk.removed.trim();
    let added = chunk.added.trim();
    if added.is_empty() {
        return format!("Remove: {removed}");
    }
    if removed.is_empty() {
        return format!("Add: {added}");
    }
    format!("Replace {removed} with {added}")
}

fn mark_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn start_id_of(base: &str) -> String {
    format!("{base}-start")
}

fn settle_focus(base: &str, lit: Option<usize>) {
    match lit {
        Some(index) => focus_on(&mark_id_of(base, index)),
        None => focus_on(&start_id_of(base)),
    }
}

struct ChunkView {
    key: Key,
    index: usize,
    base: Signal<String>,
    review: Signal<Review>,
}

roots!(ChunkView);

impl ChunkView {
    #[track_caller]
    pub fn new(base: Signal<String>, review: Signal<Review>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            base,
            review,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderRoots for ChunkView {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            index,
            base,
            review,
            ..
        } = self;

        let chunk = review.peek().chunks[index].clone();
        let is_change = chunk.is_change();
        let label = use_signal(window, cx, || change_label_of(&chunk));
        let removed = use_signal(window, cx, || chunk.removed.clone());
        let added = use_signal(window, cx, || chunk.added.clone());
        let reopen = {
            let base = base.clone();
            let index = index.clone();
            let review = review.clone();
            move || {
                review.write().reopen(index);
                settle_focus(&base.peek(), Some(index));
            }
        };
        let press_key = {
            let reopen = reopen.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_press = key == "Enter" || key == " ";
                if is_press {
                    prevent_default();
                    reopen();
                }
            }
        };
        Roots::new()
            .when(!is_change, |parent| {
                let text = SharedString::from(review.read().text_of(index));
                parent.child(text)
            })
            .when(is_change && review.read().is_waiting(index), |parent| {
                parent.child(
                    html::tag()
                        .child("")
                        .look(mark_look())
                        .id(mark_id_of(&base.peek(), index))
                        .role(Role::Button)
                        .tabindex(0)
                        .aria_label(label.peek().clone())
                        .data(
                            "lit",
                            present_if(review.read().lit == Some(index)).is_some(),
                        )
                        .on_click({
                            let index = index.clone();
                            let review = review.clone();
                            move |_| review.write().lit = Some(index)
                        })
                        .on_focus({
                            let index = index.clone();
                            let review = review.clone();
                            move |_| review.write().lit = Some(index)
                        })
                        .child(
                            div()
                                .look(cn([Look::new().line_through(), removed_look()]))
                                .child(removed.peek().clone()),
                        )
                        .child(
                            div()
                                .look(cn([Look::new().underline(), added_look()]))
                                .child(added.peek().clone()),
                        ),
                )
            })
            .when(is_change && !review.read().is_waiting(index), |parent| {
                parent.child(
                    html::tag()
                        .look(
                            Look::new()
                                .underline()
                                .text_decoration_color(theme().foreground.opacity(0.3))
                                .cursor_pointer()
                                .rounded(theme().radius_sm)
                                .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                                .focus_visible(|look| {
                                    look.ring(px(3.0), theme().ring.opacity(0.5))
                                }),
                        )
                        .role(Role::Button)
                        .tabindex(0)
                        .title("Look at this change again")
                        .on_click(move |_| reopen())
                        .on_key_down(press_key)
                        .child(review.read().text_of(index)),
                )
            })
    }
}

pub struct DiffViewer03 {
    key: Key,
}

component!(DiffViewer03);
ndekoui_gpui::default_new!(DiffViewer03);

#[allow(dead_code)]
impl DiffViewer03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DiffViewer03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let review = use_signal(window, cx, Review::new);
        let count = review.peek().chunks.len();
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let answer = {
            let base = base.clone();
            let review = review.clone();
            move |answer: Answer| {
                review.write().answer(answer);
                settle_focus(&base.peek(), review.peek().lit);
            }
        };
        let accept_rest = {
            let base = base.clone();
            let review = review.clone();
            move |_: ClickEvent| {
                review.write().answer_all(Answer::Taken);
                settle_focus(&base.peek(), None);
            }
        };
        let start_again = {
            let base = base.clone();
            let review = review.clone();
            move |_: ClickEvent| {
                review.set(Review::new());
                settle_focus(&base.peek(), review.peek().lit);
            }
        };
        let press_key = {
            let base = base.clone();
            let review = review.clone();
            move |event: KeyDownEvent| {
                let has_modifier =
                    event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                if has_modifier {
                    return;
                }
                let is_handled = review.write().press(&html::key_of(&event).to_string());
                if is_handled {
                    prevent_default();
                    settle_focus(&base.peek(), review.peek().lit);
                }
            }
        };
        html::tag()
            .look(cn([card_look(), Look::new().max_w(rems(36.0))]))
            .role(Role::Region)
            .aria_label("Suggested wording")
            .on_key_down(press_key)
            .child(
                div()
                    .look(head_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Rye loaf, shop page"),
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
                            .role(Role::Status)
                            .child(left_text_of(review.read().waiting_count())),
                    )
                    .child(
                        CopyButton::new()
                            .look(Look::new().ml_auto())
                            .text(review.read().result())
                            .label("Copy the text as it stands"),
                    ),
            )
            .child(
                html::sentence()
                    .look(Look::new().p_5().text_base().line_height(rems(2.0)))
                    .children((0..count).flat_map(|index| {
                        let chunk = ChunkView::new(base, review).key(index).index(index);
                        chunk.roots(window, cx)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .min_h(rems(3.5))
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_2p5(),
                    )
                    .when(review.read().lit.is_some(), |parent| {
                        parent
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let answer = answer.clone();
                                        move |_| answer(Answer::Taken)
                                    })
                                    .child(CheckIcon::new())
                                    .child("Accept")
                                    .child(Kbd::new().look(Look::new().ml_1()).child("Y")),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| answer(Answer::Refused))
                                    .child(XIcon::new())
                                    .child("Keep the old")
                                    .child(Kbd::new().look(Look::new().ml_1()).child("N")),
                            )
                    })
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .map(|parent| {
                                if review.read().waiting_count() > 0 {
                                    return parent.child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(accept_rest)
                                            .child("Accept the rest"),
                                    );
                                }
                                parent.child(
                                    Button::new()
                                        .id(start_id_of(&base.peek()))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(start_again)
                                        .child("Start again"),
                                )
                            }),
                    ),
            )
    }
}
