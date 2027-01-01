use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{AudioLinesIcon, PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::label::Label;
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::slider::Slider;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{
    Meter, PanelCard, hint_look, pick_look, use_delay, use_steps, well_look,
};

const MAX_LETTERS: usize = 280;

const MAKE_MS: u64 = 1_000;

const TICK_MS: u64 = 100;

const BASE_WORD_MS: f64 = 380.0;

const START_TEXT: &str = "Good morning. The museum opens at ten, and the garden is free all day. Please leave large bags at the front desk.";

#[derive(Clone)]
struct Voice {
    name: &'static str,
    character: &'static str,
    pace: f64,
}

static VOICES: [Voice; 4] = [
    Voice {
        name: "Marlow",
        character: "Low and steady, for guides",
        pace: 1.1,
    },
    Voice {
        name: "Ottilie",
        character: "Warm and close, for stories",
        pace: 1.0,
    },
    Voice {
        name: "Finch",
        character: "Bright and quick, for notices",
        pace: 0.85,
    },
    Voice {
        name: "Sorrel",
        character: "Soft and slow, for calm apps",
        pace: 1.25,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Empty,
    Making,
    Ready,
}

fn word_ms_of(voice: usize, speed: f64) -> f64 {
    let paced = BASE_WORD_MS * VOICES[voice].pace;
    paced / speed
}

fn length_ms_of(text: &str, voice: usize, speed: f64) -> f64 {
    let count = words_of(text).len() as f64;
    count * word_ms_of(voice, speed)
}

fn clock_of(milliseconds: f64) -> String {
    let total = (milliseconds / 1_000.0).round() as u64;
    let minutes = total / 60;
    let seconds = total % 60;
    format!("{minutes}:{seconds:02}")
}

fn spoken_index(elapsed: f64, voice: usize, speed: f64) -> usize {
    let index = elapsed / word_ms_of(voice, speed);
    index as usize
}

fn percent_of(elapsed: f64, length: f64) -> f64 {
    if length <= 0.0 {
        return 0.0;
    }
    let share = elapsed / length;
    share * 100.0
}

fn voice_look_of(is_picked: bool) -> Look {
    let base = Look::new().flex().items_center().gap_2p5().p_2();
    if is_picked {
        return cn([
            pick_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.08)),
        ]);
    }
    cn([
        pick_look(),
        base,
        Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04))),
    ])
}

fn word_look_of(index: usize, spoken: usize, has_started: bool) -> Look {
    let is_current = has_started && index == spoken;
    if is_current {
        return Look::new()
            .bg(theme().primary.opacity(0.15))
            .rounded(theme().radius_sm)
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    let is_ahead = has_started && index > spoken;
    if is_ahead {
        return Look::new().text_color(theme().muted_foreground).transition(
            Moves::COLORS,
            150,
            Curve::Default,
        );
    }
    Look::new().transition(Moves::COLORS, 150, Curve::Default)
}

fn letters_line_of(count: usize) -> String {
    if count > MAX_LETTERS {
        let extra = count_of(count - MAX_LETTERS, "letter", None);
        return format!("{extra} too many");
    }
    format!("{count} of {MAX_LETTERS} letters")
}

fn letters_look_of(count: usize) -> Look {
    if count > MAX_LETTERS {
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

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause the reading";
    }
    "Play the reading"
}

pub struct AiStudio09 {
    key: Key,
}

component!(AiStudio09);
ndekoui_gpui::default_new!(AiStudio09);

#[allow(dead_code)]
impl AiStudio09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || START_TEXT.to_string());
        let voice = use_signal(window, cx, || 1_usize);
        let speed = use_signal(window, cx, || 1.0);
        let stage = use_signal(window, cx, || Stage::Empty);
        let is_making = use_signal(window, cx, || false);
        let is_playing = use_signal(window, cx, || false);
        let elapsed = use_signal(window, cx, || 0.0);
        let letters = text.read().chars().count();
        let length = length_ms_of(&text.read(), voice(), speed());
        let can_make = letters > 0 && letters <= MAX_LETTERS && !is_making();
        let playing = is_playing();
        let rate = speed();
        let has_started = elapsed() > 0.0;
        let spoken = spoken_index(elapsed(), voice(), speed());

        use_delay(window, cx, is_making, MAKE_MS, {
            let elapsed = elapsed.clone();
            let is_making = is_making.clone();
            let is_playing = is_playing.clone();
            let stage = stage.clone();
            move || {
                is_making.set(false);
                stage.set(Stage::Ready);
                elapsed.set(0.0);
                is_playing.set(true);
            }
        });
        use_steps(window, cx, is_playing, TICK_MS, {
            let elapsed = elapsed.clone();
            let is_playing = is_playing.clone();
            let speed = speed.clone();
            let text = text.clone();
            let voice = voice.clone();
            move || {
                let next = *elapsed.peek() + TICK_MS as f64;
                let end = length_ms_of(&text.peek(), *voice.peek(), *speed.peek());
                if next >= end {
                    is_playing.set(false);
                    elapsed.set(0.0);
                    return;
                }
                elapsed.set(next);
            }
        });

        let forget = {
            let elapsed = elapsed.clone();
            let is_making = is_making.clone();
            let is_playing = is_playing.clone();
            let stage = stage.clone();
            move || {
                stage.set(Stage::Empty);
                is_making.set(false);
                is_playing.set(false);
                elapsed.set(0.0);
            }
        };
        let make = {
            let is_playing = is_playing.clone();
            let stage = stage.clone();
            move |_| {
                stage.set(Stage::Making);
                is_playing.set(false);
                is_making.set(true);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Read a text aloud")
            .note("Simulated reading: the words light up in time, no sound is played.")
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_4()
                            .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(14.0)])),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_2())
                            .child(
                                Label::new()
                                    .look(Look::new().flex_col().items_stretch().gap_1p5())
                                    .child("Text")
                                    .child(
                                        Textarea::new()
                                            .look(
                                                Look::new()
                                                    .min_h_32()
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .value(text())
                                            .placeholder("Write what the voice should say")
                                            .on_value_change({
                                                let forget = forget.clone();
                                                let text = text.clone();
                                                move |next: String| {
                                                    text.set(next);
                                                    forget();
                                                }
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(letters_look_of(letters))
                                    .child(letters_line_of(letters)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2p5().pt_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_between()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(div().child("Speed"))
                                            .child(
                                                div()
                                                    .look(Look::new().tabular())
                                                    .child(format!("{rate:.1}x")),
                                            ),
                                    )
                                    .child(
                                        Slider::new()
                                            .value(vec![speed()])
                                            .min(0.6)
                                            .max(1.6)
                                            .step(0.1)
                                            .thumb_labels(vec!["Reading speed".to_string()])
                                            .on_value_change({
                                                let forget = forget.clone();
                                                move |next: Vec<f64>| {
                                                    speed.set(next[0]);
                                                    forget();
                                                }
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::Group)
                            .aria_label("Voice")
                            .children(VOICES.iter().enumerate().map(|(index, option)| {
                                html::button()
                                    .key(option.name)
                                    .look(voice_look_of(voice() == index))
                                    .aria_pressed(voice() == index)
                                    .on_click({
                                        let forget = forget.clone();
                                        let voice = voice.clone();
                                        move |_| {
                                            voice.set(index);
                                            forget();
                                        }
                                    })
                                    .child(
                                        Avatar::new().look(Look::new().size_8()).seed(option.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().text_size(px(13.0)))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .block()
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(option.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .block()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(option.character),
                                            ),
                                    )
                            })),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        well_look(),
                        Look::new()
                            .flex()
                            .min_h_24()
                            .flex_col()
                            .justify_center()
                            .gap_3()
                            .p_3(),
                    ]))
                    .child(match stage() {
                        Stage::Empty => {
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(div().look(hint_look()).child(format!(
                                    "The reading lasts about {}.",
                                    clock_of(length)
                                )))
                                .child(
                                    Button::new()
                                        .disabled(!can_make)
                                        .on_click(make)
                                        .child(AudioLinesIcon::new())
                                        .child("Make the reading"),
                                )
                                .into_any_element()
                        }
                        Stage::Making => div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Status)
                            .child(Spinner::new().label("Making the reading"))
                            .child(format!("{} is reading the text", VOICES[voice()].name))
                            .into_any_element(),
                        Stage::Ready => Roots::new()
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        Button::new()
                                            .look(Look::new().rounded_full())
                                            .size(ButtonSize::Icon)
                                            .aria_label(play_label_of(playing))
                                            .on_click({
                                                let playing = playing.clone();
                                                move |_| is_playing.set(!playing)
                                            })
                                            .map(|parent| {
                                                if playing {
                                                    return parent.child(PauseIcon::new());
                                                }
                                                parent.child(PlayIcon::new())
                                            }),
                                    )
                                    .child(
                                        Meter::new()
                                            .value(percent_of(elapsed(), length))
                                            .label("Reading progress"),
                                    )
                                    .child(
                                        LevelBars::new()
                                            .look(Look::new().h_4().gap(px(2.0)))
                                            .is_active(playing)
                                            .count(5)
                                            .bar_look(Look::new().w(px(2.0))),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!(
                                                "{} of {}",
                                                clock_of(elapsed()),
                                                clock_of(length)
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.625)),
                                    )
                                    .children(
                                        words_of(&text.read()).into_iter().enumerate().flat_map(
                                            |(index, word)| {
                                                Roots::new()
                                                    .child(
                                                        div()
                                                            .id(index)
                                                            .look(word_look_of(
                                                                index,
                                                                spoken,
                                                                has_started,
                                                            ))
                                                            .child(word),
                                                    )
                                                    .child(" ")
                                            },
                                        ),
                                    ),
                            )
                            .into_any_element(),
                    }),
            )
    }
}
