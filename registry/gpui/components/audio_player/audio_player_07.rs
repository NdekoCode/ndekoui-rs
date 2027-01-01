use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, MediaSeekBar, PlayButton,
    use_media_player,
};

use super::parts::cover_art::CoverArt;
use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look};

const TRACK: Track = TRACKS[3];

const DURATION: f64 = 48_000.0;

const SOUND: &str = "/audio/harbour-light-short.m4a";

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(28.0)).overflow_hidden()
}

const LINES: [(f64, &str); 11] = [
    (0.0, "Leave the kettle, leave the light"),
    (4_200.0, "Boats are talking in the bay"),
    (8_600.0, "Somebody has painted white"),
    (12_900.0, "Every hour of the day"),
    (17_400.0, "Harbour light, harbour light"),
    (21_000.0, "Keep a chair for me tonight"),
    (25_300.0, "I have walked the longer road"),
    (29_800.0, "With the weather in my coat"),
    (34_100.0, "Carried more than I was owed"),
    (38_500.0, "Set it down inside a boat"),
    (43_000.0, "Harbour light, harbour light"),
];

const LINE_HEIGHT: usize = 40;

const REACH: usize = 2;

fn window_look() -> Look {
    Look::new()
        .relative()
        .h(rems(12.5))
        .overflow_hidden()
        .mask_fade(Edge::Top, relative(0.0), relative(0.3))
        .mask_fade(Edge::Bottom, relative(0.0), relative(0.3))
}

fn lyrics_look() -> Look {
    Look::new()
        .pt_20()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .w_full()
        .items_center()
        .rounded(theme().radius_md)
        .px_4()
        .text_left()
        .text_base()
        .line_height(rems(1.5))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .sm(|look| look.text_lg().line_height(rems(1.75)))
}

fn line_index_at(position: f64) -> usize {
    let index = LINES.iter().rposition(|(start, _)| *start <= position);
    index.unwrap_or_default()
}

fn lyrics_style_of(current: usize) -> Look {
    let offset = current * LINE_HEIGHT;
    Look::new().translate_y(-(px(offset as f32)))
}

fn line_tone_of(index: usize, current: usize) -> Look {
    if index == current {
        return Look::new().opacity(1.0);
    }
    if index < current {
        return Look::new().opacity(0.6).hover(|look| look.opacity(0.8));
    }
    Look::new().opacity(0.7).hover(|look| look.opacity(0.9))
}

fn is_out_of_reach(index: usize, current: usize) -> bool {
    index.abs_diff(current) > REACH
}

pub struct AudioPlayer07 {
    key: Key,
}

component!(AudioPlayer07);
ndekoui_gpui::default_new!(AudioPlayer07);

#[allow(dead_code)]
impl AudioPlayer07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::source(SOUND).or_silent(DURATION));
        let current = line_index_at(player.position());
        let sing_from = {
            let player = player.clone();
            move |start: f64| {
                player.seek(start);
                player.play();
            }
        };
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Harbour light by Marlow Quay")
            .child(
                MediaControls::new()
                    .child(
                        div().look(window_look()).child(
                            div()
                                .look(cn([lyrics_look(), lyrics_style_of(current)]))
                                .role(Role::List)
                                .aria_label("Lyrics")
                                .children(LINES.into_iter().enumerate().map(
                                    |(index, (start, text))| {
                                        div().id(index).child(
                                            html::button()
                                                .look(cn([
                                                    line_look(),
                                                    line_tone_of(index, current),
                                                ]))
                                                .inert(is_out_of_reach(index, current))
                                                .when(index == current, |parent| {
                                                    parent.aria_current("true")
                                                })
                                                .on_click({
                                                    let sing_from = sing_from.clone();
                                                    move |_| sing_from(start)
                                                })
                                                .child(
                                                    div().look(Look::new().truncate()).child(text),
                                                ),
                                        )
                                    },
                                )),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1().p_3())
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label("Seek in Harbour light"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(CoverArt::new(TRACK.cover).look(Look::new().size_10()))
                                    .child(TrackLabel::new(TRACK).look(Look::new().flex_1()))
                                    .child(MediaClock::new().player(player))
                                    .child(PlayButton::new().player(player)),
                            ),
                    ),
            )
    }
}
