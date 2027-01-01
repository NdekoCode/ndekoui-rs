use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::surface::{card_look, enter_look};

fn removed_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .text_decoration_color(theme().destructive.opacity(0.6))
        .line_through()
}

fn added_look() -> Look {
    Look::new()
        .text_color(theme().success_foreground)
        .underline()
        .text_decoration_color(theme().success.opacity(0.6))
}

fn suggestion_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded(px(3.0))
        .px_0p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("active", |look| look.bg(theme().primary.opacity(0.1)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Suggestion {
    author: &'static str,
    reason: &'static str,
    removed: &'static str,
    added: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Text(&'static str),
    Suggested(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Accepted,
    Refused,
}

type Verdicts = [Option<Verdict>; SUGGESTION_COUNT];

const SUGGESTION_COUNT: usize = 4;

static SUGGESTIONS: [Suggestion; SUGGESTION_COUNT] = [
    Suggestion {
        author: "Ilan Brandt",
        reason: "Say what people get first",
        removed: "It is now possible to export",
        added: "You can export",
    },
    Suggestion {
        author: "Noor Haddad",
        reason: "The button has a new name",
        removed: "Generate",
        added: "Prepare",
    },
    Suggestion {
        author: "Ilan Brandt",
        reason: "Nobody needs this sentence",
        removed: "This was a long awaited feature. ",
        added: "",
    },
    Suggestion {
        author: "Noor Haddad",
        reason: "Tell them how long it takes",
        removed: "",
        added: ", usually within a minute",
    },
];

const PIECES: [Piece; 8] = [
    Piece::Suggested(0),
    Piece::Text(
        " every table of your workspace as one archive. Open the settings, choose the tables, then press ",
    ),
    Piece::Suggested(1),
    Piece::Text(" the archive. "),
    Piece::Suggested(2),
    Piece::Text("We send the link by email"),
    Piece::Suggested(3),
    Piece::Text(". It stays valid for seven days."),
];

fn step_from(verdicts: &Verdicts, from: usize, is_forward: bool) -> Option<usize> {
    let count = verdicts.len();
    let mut offsets = 1..=count;
    let wanted = offsets.find(|offset| {
        let index = index_at(from, *offset, count, is_forward);
        verdicts[index].is_none()
    })?;
    Some(index_at(from, wanted, count, is_forward))
}

fn index_at(from: usize, offset: usize, count: usize, is_forward: bool) -> usize {
    match is_forward {
        true => (from + offset) % count,
        false => (from + count - offset) % count,
    }
}

fn open_count_of(verdicts: &Verdicts) -> usize {
    verdicts.iter().filter(|verdict| verdict.is_none()).count()
}

fn accepted_count_of(verdicts: &Verdicts) -> usize {
    let accepted = verdicts
        .iter()
        .filter(|verdict| **verdict == Some(Verdict::Accepted));
    accepted.count()
}

fn settled_text_of(suggestion: &Suggestion, verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Accepted => suggestion.added,
        Verdict::Refused => suggestion.removed,
    }
}

fn filled(verdicts: &Verdicts, verdict: Verdict) -> Verdicts {
    verdicts.map(|current| current.or(Some(verdict)))
}

fn status_of(verdicts: &Verdicts) -> String {
    let open = open_count_of(verdicts);
    if open > 0 {
        return count_of(open, "open suggestion", None);
    }
    let accepted = accepted_count_of(verdicts);
    let refused = verdicts.len() - accepted;
    format!("{accepted} accepted, {refused} refused")
}

fn change_text_of(suggestion: &Suggestion) -> &'static str {
    match (suggestion.removed.is_empty(), suggestion.added.is_empty()) {
        (true, _) => "Addition",
        (_, true) => "Removal",
        _ => "Replacement",
    }
}

pub struct Editor06 {
    key: Key,
}

component!(Editor06);
ndekoui_gpui::default_new!(Editor06);

#[allow(dead_code)]
impl Editor06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let verdicts = use_signal(window, cx, || [None; SUGGESTION_COUNT]);
        let history = use_signal(window, cx, Vec::<Verdicts>::new);
        let active = use_signal(window, cx, || 0_usize);
        let current = verdicts();
        let is_open = open_count_of(&current) > 0;
        let shown = SUGGESTIONS[active()];
        let change = {
            let active = active.clone();
            let history = history.clone();
            let verdicts = verdicts.clone();
            move |next: Verdicts| {
                let before = *verdicts.peek();
                history.write().push(before);
                verdicts.set(next);
                let following = step_from(&next, *active.peek(), true);
                if let Some(index) = following {
                    active.set(index);
                }
            }
        };
        let settle = {
            let active = active.clone();
            let change = change.clone();
            let verdicts = verdicts.clone();
            move |verdict: Verdict| {
                let mut next = *verdicts.peek();
                next[*active.peek()] = Some(verdict);
                change(next);
            }
        };
        let settle_all = {
            let verdicts = verdicts.clone();
            move |verdict: Verdict| {
                let next = filled(&verdicts.peek(), verdict);
                change(next);
            }
        };
        let step = {
            let active = active.clone();
            let verdicts = verdicts.clone();
            move |is_forward: bool| {
                let next = step_from(&verdicts.peek(), *active.peek(), is_forward);
                if let Some(index) = next {
                    active.set(index);
                }
            }
        };
        let undo = {
            let active = active.clone();
            let history = history.clone();
            move |_| {
                let before = history.write().pop();
                if let Some(before) = before {
                    verdicts.set(before);
                    let is_settled = before[*active.peek()].is_some();
                    let open = step_from(&before, *active.peek(), true).filter(|_| is_settled);
                    if let Some(index) = open {
                        active.set(index);
                    }
                }
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new().w_full().max_w(rems(36.0)).p_1p5(),
            ]))
            .role(Role::Region)
            .aria_label("Suggested changes")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().p_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Exporting your workspace"),
                    )
                    .child(
                        html::sentence()
                            .look(Look::new().text_sm().line_height(rems(1.75)))
                            .children(
                                PIECES
                                    .into_iter()
                                    .flat_map(|piece| piece_words(piece, &current, active)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .map(|parent| {
                        if is_open {
                            return parent
                                .child(
                                    div()
                                        .id(active())
                                        .look(cn([
                                            enter_look(),
                                            Look::new().flex().items_start().gap_2p5(),
                                        ]))
                                        .child(
                                            Avatar::new()
                                                .look(Look::new().size_7())
                                                .seed(shown.author),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .flex_col(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .truncate()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(shown.author),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(format!(
                                                            "{}: {}",
                                                            change_text_of(&shown),
                                                            shown.reason
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_shrink_0())
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::IconSm)
                                                        .aria_label("Previous suggestion")
                                                        .on_click({
                                                            let step = step.clone();
                                                            move |_| step(false)
                                                        })
                                                        .child(ChevronUpIcon::new()),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::IconSm)
                                                        .aria_label("Next suggestion")
                                                        .on_click(move |_| step(true))
                                                        .child(ChevronDownIcon::new()),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_wrap().gap_2())
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let settle = settle.clone();
                                                    move |_| settle(Verdict::Accepted)
                                                })
                                                .child(CheckIcon::new())
                                                .child("Accept"),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| settle(Verdict::Refused))
                                                .child(XIcon::new())
                                                .child("Refuse"),
                                        )
                                        .child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .sm(|look| look.ml_auto()),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let settle_all = settle_all.clone();
                                                    move |_| settle_all(Verdict::Accepted)
                                                })
                                                .child("Accept all"),
                                        )
                                        .child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| settle_all(Verdict::Refused))
                                                .child("Refuse all"),
                                        ),
                                );
                        }
                        parent.child(
                            div()
                                .look(cn([enter_look(), Look::new().text_size(px(13.0))]))
                                .child("Every suggestion has an answer. The text above is ready."),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_7()
                                    .items_center()
                                    .justify_between(),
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
                                    .child(status_of(&current)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(history.read().is_empty())
                                    .on_click(undo)
                                    .child(UndoIcon::new())
                                    .child("Undo"),
                            ),
                    ),
            )
    }
}

/// The words of a suggestion, the ones that leave before the ones that come.
fn suggested_words(suggestion: &Suggestion) -> Vec<(&'static str, Look)> {
    let removed = suggestion.removed.split_inclusive(' ');
    let added = suggestion.added.split_inclusive(' ');
    let removed = removed.map(|word| (word, removed_look()));
    let added = added.map(|word| (word, added_look()));
    removed.chain(added).collect()
}

/// The corners and the room at both ends: together the words look like one marked text.
fn word_edges(is_first: bool, is_last: bool) -> Look {
    let look = Look::new().px_0().rounded_none();
    let look = if is_first {
        look.pl_0p5().rounded_l(px(3.0))
    } else {
        look
    };
    if is_last {
        return look.pr_0p5().rounded_r(px(3.0));
    }
    look
}

/// A piece word by word, so that its lines break as those of a text do. The first word of a
/// suggestion is the one the keyboard reaches.
fn piece_words(piece: Piece, verdicts: &Verdicts, active: Signal<usize>) -> Vec<AnyElement> {
    let picked = match piece {
        Piece::Text(text) => return vec![text.into_any_element()],
        Piece::Suggested(index) => index,
    };
    let suggestion = SUGGESTIONS[picked];
    if let Some(verdict) = verdicts[picked] {
        let text = settled_text_of(&suggestion, verdict);
        return vec![text.into_any_element()];
    }
    let is_active = picked == active();
    let label = format!("{} by {}", change_text_of(&suggestion), suggestion.author);
    let words = suggested_words(&suggestion);
    let last = words.len().saturating_sub(1);
    let boxes = words
        .into_iter()
        .enumerate()
        .map(|(index, (word, word_look))| {
            let is_first = index == 0;
            let edges = word_edges(is_first, index == last);
            html::tag()
                .key(picked * 100 + index)
                .look(cn([suggestion_look(), word_look, edges]))
                .data("active", is_active)
                .on_click(move |_| active.set(picked))
                .when(is_first, |word| {
                    word.role(Role::Button)
                        .tabindex(0)
                        .aria_label(label.clone())
                        .on_key_down(move |event| {
                            if html::key_of(&event) == WebKey::Enter {
                                active.set(picked);
                            }
                        })
                })
                .child(word)
                .into_any_element()
        });
    boxes.collect()
}
