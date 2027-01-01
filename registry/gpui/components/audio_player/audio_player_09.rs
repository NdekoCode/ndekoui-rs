use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, use_media_player,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;
use crate::components::ui::waveform::{Waveform, sketched_samples};

use super::parts::tracks::card_look;

const DURATION: f64 = 96_000.0;

const BAR_COUNT: usize = 80;

const SEED: f64 = 11.0;

const ROUGH_LEVEL: f64 = 0.55;

const QUIETER: f64 = 69.0;

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(36.0)).p_4()
}

fn mix_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn heard_mix_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.04))
}

fn silent_mix_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .descendants("role=slider", |look| look.opacity(0.5))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mix {
    Before,
    After,
}

impl Mix {
    fn id(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Before => "Before",
            Self::After => "After",
        }
    }

    fn sound(self) -> &'static str {
        match self {
            Self::Before => "/audio/paper-lanterns-before.m4a",
            Self::After => "/audio/paper-lanterns-after.m4a",
        }
    }

    fn from_id(id: &str) -> Self {
        if id == "after" {
            return Self::After;
        }
        Self::Before
    }
}

const MIXES: [Mix; 2] = [Mix::Before, Mix::After];

fn options_of(mix: Mix) -> MediaOptions {
    MediaOptions::source(mix.sound()).or_silent(DURATION)
}

fn volume_of(mix: Mix, is_matched: bool) -> f64 {
    let is_quieter = mix == Mix::Before && !is_matched;
    if is_quieter {
        return QUIETER;
    }
    100.0
}

fn segments() -> Vec<Segment> {
    MIXES
        .into_iter()
        .map(|mix| Segment::new(mix.id(), mix.label()))
        .collect()
}

fn samples_of(mix: Mix, is_matched: bool) -> Vec<f64> {
    let samples = sketched_samples(BAR_COUNT, SEED);
    if mix == Mix::After {
        return samples;
    }
    if is_matched {
        return samples.into_iter().map(f64::sqrt).collect();
    }
    let quieter = samples.into_iter().map(|sample| sample * ROUGH_LEVEL);
    quieter.collect()
}

fn mix_look_of(is_heard: bool) -> Look {
    if is_heard {
        return heard_mix_look();
    }
    silent_mix_look()
}

fn level_words_of(is_matched: bool) -> &'static str {
    if is_matched {
        return "Both mixes play at the same loudness";
    }
    "After plays 3.2 dB louder"
}

pub struct AudioPlayer09 {
    key: Key,
}

component!(AudioPlayer09);
ndekoui_gpui::default_new!(AudioPlayer09);

#[allow(dead_code)]
impl AudioPlayer09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(Mix::Before));
        let switch_id = use_id(window, cx);
        let heard = use_signal(window, cx, || Mix::Before);
        let is_matched = use_signal(window, cx, || true);
        let choose = {
            let heard = heard.clone();
            let is_matched = is_matched.clone();
            let player = player.clone();
            move |mix: Mix| {
                let was_playing = *player.is_playing.peek();
                let position = *player.position.peek();
                let is_matched = *is_matched.peek();
                heard.set(mix);
                if !was_playing {
                    player.pause();
                }
                player.load(options_of(mix).starting_at(position));
                player.set_volume(volume_of(mix, is_matched));
            }
        };
        let match_loudness = {
            let heard = heard.clone();
            let is_matched = is_matched.clone();
            let player = player.clone();
            move |next: bool| {
                is_matched.set(next);
                player.set_volume(volume_of(*heard.peek(), next));
            }
        };
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                AudioPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Compare two mixes of Paper lanterns")
                    .child(
                        MediaControls::new()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_3())
                                    .child(PlayButton::new().player(player))
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Paper lanterns"),
                                            )
                                            .child(MediaClock::new().player(player)),
                                    )
                                    .child(
                                        Segments::new()
                                            .value(heard().id())
                                            .segments(segments())
                                            .on_value_change(move |id: String| {
                                                choose(Mix::from_id(&id))
                                            })
                                            .label("Mix you hear"),
                                    ),
                            )
                            .children(MIXES.into_iter().map(|mix| {
                                div()
                                    .id(mix.id())
                                    .look(cn([mix_look(), mix_look_of(heard() == mix)]))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .w_11()
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(mix.label()),
                                    )
                                    .child(
                                        Waveform::new()
                                            .samples(samples_of(mix, is_matched()))
                                            .position(player.position())
                                            .duration(player.duration())
                                            .on_seek({
                                                let player = player.clone();
                                                move |target| player.seek(target)
                                            })
                                            .label(format!("Seek in the {} mix", mix.id())),
                                    )
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().items_center().gap_3().px_2())
                    .child(
                        html::label()
                            .look(Look::new().min_w_0().flex_1())
                            .r#for(switch_id.clone())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Match loudness"),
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
                                    .child(level_words_of(is_matched())),
                            ),
                    )
                    .child(
                        Switch::new()
                            .id(switch_id.clone())
                            .checked(is_matched())
                            .on_checked_change(match_loudness),
                    ),
            )
    }
}
