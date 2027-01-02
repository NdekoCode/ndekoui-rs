use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::switch::Switch;
use crate::components::ui::tags_input::TagsInput;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.grid_cols(2))
}

fn notice_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

const SHORTEST: usize = 3;

const NOTICES: [(&str, &str); 5] = [
    ("Board", "The water is cut on Friday from 9 to 11."),
    ("Flat 12", "Selling a bike, almost new, ask for the price."),
    ("Flat 4", "Did anybody find a grey cat near the garage?"),
    ("Board", "The garage door is repaired."),
    ("Flat 21", "Party on Saturday, sorry for the noise."),
];

fn first_words() -> Vec<String> {
    vec!["garage".to_string(), "water".to_string()]
}

fn problem_of(word: &str) -> Option<String> {
    let is_short = word.chars().count() < SHORTEST;
    is_short.then(|| format!("Use at least {SHORTEST} letters, or everything rings."))
}

fn matched_in(words: &[String], text: &str) -> Option<String> {
    let text = text.to_lowercase();
    let found = words
        .iter()
        .find(|word| text.contains(&word.to_lowercase()));
    found.cloned()
}

fn alert_of(words: &[String], from: &str, text: &str, has_board: bool) -> Option<String> {
    if let Some(word) = matched_in(words, text) {
        return Some(format!("Rings for {word}"));
    }
    let is_board = from == "Board";
    (is_board && has_board).then(|| "Rings, from the board".to_string())
}

fn tone_of(is_ringing: bool) -> Look {
    if is_ringing {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().text_color(theme().muted_foreground)
}

fn count_text_of(words: &[String], has_board: bool) -> String {
    let ringing = NOTICES
        .iter()
        .filter(|(from, text)| alert_of(words, from, text, has_board).is_some());
    let count = ringing.count();
    let whole = NOTICES.len();
    format!("{count} of the last {whole} notices would have rung.")
}

pub struct TagsInput03 {
    key: Key,
}

component!(TagsInput03);
ndekoui_gpui::default_new!(TagsInput03);

#[allow(dead_code)]
impl TagsInput03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TagsInput03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = use_signal(window, cx, first_words);
        let has_board = use_signal(window, cx, || false);
        let count_text = count_text_of(&words.read(), has_board());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Building alerts")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Ring only when it matters"),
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
                                        "Your phone rings when a notice contains one of these words.",
                                    ),
                            ),
                    )
                    .child(
                        TagsInput::new()
                            .label("Words to watch")
                            .placeholder("Add a word")
                            .max(6)
                            .value(words())
                            .validate(move |word: String| problem_of(&word))
                            .on_value_change({
                                let words = words.clone();
                                move |next: Vec<String>| words.set(next)
                            }),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .text_size(px(13.0)),
                            )
                            .child("Always ring for the board")
                            .child(
                                Switch::new()
                                    .checked(has_board())
                                    .on_checked_change({
                                        let has_board = has_board.clone();
                                        move |next: bool| has_board.set(next)
                                    }),
                            ),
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
                            .child(count_text),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                    .role(Role::List)
                    .aria_label("Last notices")
                    .children(
                        NOTICES
                            .into_iter()
                            .map(|(from, text)| {
                                div()
                                    .id(text)
                                    .look(
                                        cn([
                                            notice_look(),
                                            tone_of(
                                                alert_of(&words.read(), from, text, has_board()).is_some(),
                                            ),
                                        ]),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .justify_between()
                                                    .gap_2()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(from)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().text_color(theme().primary_ink).truncate(),
                                                    )
                                                    .child(
                                                        alert_of(&words.read(), from, text, has_board())
                                                            .unwrap_or_default(),
                                                    ),
                                            ),
                                    )
                                    .child(div().look(Look::new()).child(text))
                            }),
                    ),
            )
    }
}
