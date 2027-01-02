use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

const LABEL: &str = "Start a project";

fn is_joined_script(letter: char) -> bool {
    let code = u32::from(letter);
    let is_arabic_to_myanmar = (0x0600..=0x109F).contains(&code);
    let is_khmer_to_mongolian = (0x1780..=0x18AF).contains(&code);
    let is_arabic_form_a = (0xFB50..=0xFDFF).contains(&code);
    let is_arabic_form_b = (0xFE70..=0xFEFF).contains(&code);
    let is_from_asia = is_arabic_to_myanmar || is_khmer_to_mongolian;
    let is_arabic_form = is_arabic_form_a || is_arabic_form_b;
    is_from_asia || is_arabic_form
}

fn rolling_pieces_of(label: &str) -> Vec<String> {
    let is_joined = label.chars().any(is_joined_script);
    if is_joined {
        return vec![label.to_string()];
    }
    label.chars().map(String::from).collect()
}

const LETTER_STAGGER_MS: i32 = 12;

fn roll_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .whitespace_nowrap()
}

fn letter_delay_of(index: i32) -> Look {
    let delay = index * LETTER_STAGGER_MS;
    Look::new().transition_delay(delay as u64)
}

pub struct Button57 {
    key: Key,
}

component!(Button57);
ndekoui_gpui::default_new!(Button57);

#[allow(dead_code)]
impl Button57 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button57 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let pieces = rolling_pieces_of(LABEL);
        Button::new()
            .variant(ButtonVariant::Outline)
            .aria_label(LABEL)
            .child(
                div()
                    .look(Look::new().relative().flex().overflow_hidden())
                    .data("aria-hidden", true)
                    .children((0..).zip(pieces).map(|(index, letter)| {
                        div()
                            .id(index)
                            .look(Look::new().relative().flex().flex_col())
                            .child(
                                div()
                                    .look(cn([
                                        cn([
                                            roll_look(),
                                            Look::new().group_hover("button", |look| {
                                                look.translate_y(relative(-1.0))
                                            }),
                                        ]),
                                        letter_delay_of(index),
                                    ]))
                                    .child(letter.clone()),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        cn([
                                            roll_look(),
                                            Look::new()
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .top_full()
                                                .group_hover("button", |look| {
                                                    look.translate_y(relative(-1.0))
                                                }),
                                        ]),
                                        letter_delay_of(index),
                                    ]))
                                    .child(letter),
                            )
                    })),
            )
    }
}
