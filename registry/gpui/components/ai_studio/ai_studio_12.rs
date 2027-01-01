use std::ops::Range;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::EraserIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{Meter, PanelCard, hint_look, well_look};

const WINDOW: usize = 400;

const PRICE_PER_MILLION: f64 = 3.0;

const START_TEXT: &str = "Summarise the maintenance log for bay 12.\nKeep the temperatures, drop the greetings, and flag anything above 80.5 degrees.";

fn token_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .rounded(px(3.0))
        .whitespace_normal()
        .line_height(px(16.0))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
}

fn word_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .max_w_full()
        .min_h_7()
}

fn picked_look() -> Look {
    Look::new().ring(px(1.0), theme().foreground.opacity(0.6))
}

fn tokens_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .max_h_56()
        .overflow_y_scroll()
        .rounded(theme().radius_md)
        .p_1()
        .text_size(px(13.0))
        .line_height(rems(1.75))
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.4)))
}

const TINTS: [fn() -> Look; 5] = [
    || Look::new().bg(theme().series_1.opacity(0.24)),
    || Look::new().bg(theme().series_2.opacity(0.24)),
    || Look::new().bg(theme().series_3.opacity(0.24)),
    || Look::new().bg(theme().series_4.opacity(0.24)),
    || Look::new().bg(theme().series_5.opacity(0.24)),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Word,
    Number,
    Mark,
    Space,
}

fn kind_of(letter: char) -> Kind {
    if letter.is_alphabetic() {
        return Kind::Word;
    }
    if letter.is_ascii_digit() {
        return Kind::Number;
    }
    if letter.is_whitespace() {
        return Kind::Space;
    }
    Kind::Mark
}

fn longest_of(kind: Kind) -> usize {
    match kind {
        Kind::Word => 5,
        Kind::Number => 3,
        Kind::Mark | Kind::Space => 1,
    }
}

fn is_lone_space(piece: &str) -> bool {
    piece == " "
}

fn pieces_of(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut length = 0;
    let mut previous = Kind::Mark;
    for letter in text.chars() {
        let kind = kind_of(letter);
        let last_is_space = pieces.last().is_some_and(|piece| is_lone_space(piece));
        let joins_space = last_is_space && kind == Kind::Word;
        let has_room = length < longest_of(kind);
        let continues = kind == previous && has_room && !pieces.is_empty();
        previous = kind;
        if joins_space || continues {
            if let Some(piece) = pieces.last_mut() {
                piece.push(letter);
            }
            length += 1;
            if joins_space {
                length = 1;
            }
            continue;
        }
        pieces.push(letter.to_string());
        length = 1;
    }
    pieces
}

fn is_space(piece: &str) -> bool {
    piece.trim().is_empty()
}

fn starts_word(piece: &str, before: &str) -> bool {
    let opens_with_space = piece.starts_with(' ') && !is_lone_space(piece);
    opens_with_space || is_space(before)
}

/// The pieces that no line may part, as ranges of their numbers.
fn words_of(pieces: &[String]) -> Vec<Range<usize>> {
    let mut words: Vec<Range<usize>> = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let before = index.checked_sub(1).map(|last| pieces[last].as_str());
        let is_first = before.is_none_or(|before| starts_word(piece, before));
        if is_first {
            words.push(index..index + 1);
            continue;
        }
        if let Some(word) = words.last_mut() {
            word.end = index + 1;
        }
    }
    words
}

fn id_of(piece: &str) -> u32 {
    let mut value = 7_u32;
    for byte in piece.bytes() {
        value = value.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    value % 50_000
}

fn style_of(index: usize, is_tinted: bool) -> Look {
    if !is_tinted {
        return Look::new();
    }
    (TINTS[index % TINTS.len()])()
}

fn token_look_of(is_picked: bool) -> Look {
    if is_picked {
        return cn([token_look(), picked_look()]);
    }
    token_look()
}

fn picked_after(key: &str, picked: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, picked) {
        ("ArrowRight", None) => Some(0),
        ("ArrowRight", Some(index)) => Some((index + 1).min(last)),
        ("ArrowLeft", Some(index)) => Some(index.saturating_sub(1)),
        ("Home", _) => Some(0),
        ("End", _) => Some(last),
        ("Escape", _) => None,
        _ => picked,
    }
}

fn is_moving(key: &str) -> bool {
    matches!(key, "ArrowRight" | "ArrowLeft" | "Home" | "End")
}

fn shown_piece_of(piece: &str) -> String {
    piece.replace('\n', "line break").replace(' ', "\u{00b7}")
}

fn detail_of(pieces: &[String], picked: Option<usize>) -> String {
    let piece = picked.and_then(|index| pieces.get(index));
    let Some(piece) = piece else {
        return "Point at a token, or use the arrow keys, to read its number.".to_string();
    };
    let shown = shown_piece_of(piece);
    let id = id_of(piece);
    let letters = count_of(piece.chars().count(), "letter", None);
    format!("\"{shown}\" is number {id}, {letters}")
}

fn cost_of(tokens: usize) -> String {
    let cost = tokens as f64 * PRICE_PER_MILLION / 1_000_000.0;
    format!("${cost:.6}")
}

fn fill_of(tokens: usize) -> f64 {
    let share = tokens as f64 / WINDOW as f64;
    share.min(1.0) * 100.0
}

fn window_line_of(tokens: usize) -> String {
    if tokens > WINDOW {
        let extra = count_of(tokens - WINDOW, "token", None);
        return format!("{extra} over the limit of {WINDOW}");
    }
    format!("{} left of {WINDOW}", WINDOW - tokens)
}

fn window_look_of(tokens: usize) -> Look {
    if tokens > WINDOW {
        return Look::new()
            .text_color(theme().destructive_ink)
            .text_xs()
            .line_height(rems(1.0))
            .tabular();
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

pub struct AiStudio12 {
    key: Key,
}

component!(AiStudio12);
ndekoui_gpui::default_new!(AiStudio12);

#[allow(dead_code)]
impl AiStudio12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || START_TEXT.to_string());
        let is_tinted = use_signal(window, cx, || true);
        let picked = use_signal(window, cx, || None::<usize>);
        let pieces = pieces_of(&text.read());
        let tokens = pieces.len();
        let letters = text.read().chars().count();

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Token counter")
            .hint("How a model cuts your text into pieces.")
            .note("Approximate cut, illustrative numbers and price. Each model has its own.")
            .action(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .disabled(tokens == 0)
                    .on_click({
                        let picked = picked.clone();
                        let text = text.clone();
                        move |_| {
                            text.set(String::new());
                            picked.set(None);
                        }
                    })
                    .child(EraserIcon::new())
                    .child("Clear text")
                    .into_any_element(),
            )
            .child(
                Textarea::new()
                    .look(Look::new().min_h_24())
                    .value(text())
                    .aria_label("Text to count")
                    .placeholder("Type or paste a text")
                    .on_value_change({
                        let picked = picked.clone();
                        move |next: String| {
                            text.set(next);
                            picked.set(None);
                        }
                    }),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_3())
                    .child(
                        div().child(div().look(hint_look()).child("Tokens")).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular(),
                                )
                                .child(tokens.to_string()),
                        ),
                    )
                    .child(
                        div().child(div().look(hint_look()).child("Letters")).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular(),
                                )
                                .child(letters.to_string()),
                        ),
                    )
                    .child(
                        div()
                            .child(div().look(hint_look()).child("Cost to send"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular()
                                            .whitespace_nowrap()
                                            .max_sm(|look| look.text_lg().line_height(rems(1.75))),
                                    )
                                    .child(cost_of(tokens)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        Meter::new()
                            .value(fill_of(tokens))
                            .label("Share of the limit"),
                    )
                    .child(
                        div()
                            .look(window_look_of(tokens))
                            .child(window_line_of(tokens)),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        well_look(),
                        Look::new().flex().flex_col().gap_3().p_3(),
                    ]))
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
                            .child(div().look(hint_look()).child(detail_of(&pieces, picked())))
                            .child(
                                Label::new()
                                    .look(Look::new().font_weight(FontWeight::NORMAL))
                                    .child(Switch::new().checked(is_tinted()).on_checked_change({
                                        let is_tinted = is_tinted.clone();
                                        move |next: bool| is_tinted.set(next)
                                    }))
                                    .child("Show the cuts"),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(tokens_look())
                            .tabindex(0)
                            .role(Role::Group)
                            .aria_label("Tokens")
                            .on_mouse_leave({
                                let picked = picked.clone();
                                move |_| picked.set(None)
                            })
                            .on_key_down({
                                let picked = picked.clone();
                                let tokens = tokens.clone();
                                move |event: KeyDownEvent| {
                                    let key = html::key_of(&event).to_string();
                                    if is_moving(&key) {
                                        prevent_default();
                                    }
                                    picked.set(picked_after(&key, picked(), tokens));
                                }
                            })
                            .when(tokens == 0, |parent| {
                                parent.child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("The pieces appear here as you type."),
                                )
                            })
                            .children(words_of(&pieces).into_iter().flat_map(|word| {
                                let last = &pieces[word.end - 1];
                                let ends_line = last.contains('\n');
                                let line_break = div().look(Look::new().w_full().h_0());
                                let tokens = word.map(|index| {
                                    let piece = &pieces[index];
                                    html::tag()
                                        .key(index)
                                        .look(cn([
                                            token_look_of(picked() == Some(index)),
                                            style_of(index, is_tinted()),
                                        ]))
                                        .on_mouse_enter({
                                            let picked = picked.clone();
                                            move |_| picked.set(Some(index))
                                        })
                                        .on_click({
                                            let picked = picked.clone();
                                            move |_| picked.set(Some(index))
                                        })
                                        .child(piece.replace('\n', ""))
                                });
                                Roots::new()
                                    .child(div().look(word_look()).children(tokens))
                                    .when(ends_line, |roots| roots.child(line_break))
                            })),
                    ),
            )
    }
}
