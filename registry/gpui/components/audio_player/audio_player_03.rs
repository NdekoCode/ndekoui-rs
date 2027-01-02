use gpui::Role;
use ndekoui_gpui::look;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, VolumeControl,
};

use super::parts::cover_art::{Cover, CoverArt};
use super::parts::playlist::{Transport, use_playlist};
use super::parts::track_row::TrackRow;
use super::parts::tracks::{TRACKS, Track, card_look};

fn root_look() -> Look {
    Look::new().container().w_full().max_w(rems(42.0)).p_4()
}

fn layout_look() -> Look {
    Look::new().grid().gap_4().at_container(px(512.0), |look| {
        look.grid_columns(&[look::Track::Rem(14.0), look::Track::Fr(1.0)])
    })
}

fn album_length_of(tracks: &[Track]) -> String {
    let durations = tracks.iter().map(|track| track.duration);
    let total: f64 = durations.sum();
    let count = tracks.len();
    let clock = format_clock(total);
    format!("{count} tracks, {clock}")
}

pub struct AudioPlayer03 {
    key: Key,
}

component!(AudioPlayer03);
ndekoui_gpui::default_new!(AudioPlayer03);

#[allow(dead_code)]
impl AudioPlayer03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let playlist = use_playlist(window, cx, &TRACKS, TRACKS[0]);
        let player = playlist.player;
        let track = playlist.track();
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Rooms by the water")
            .child(
                MediaControls::new()
                    .look(layout_look())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                // The square would count its height before its largest width.
                                div().look(Look::new().w_full().max_w_56()).child(
                                    CoverArt::new(Cover::Harbour)
                                        .look(Look::new().w_full().rounded(theme().radius_lg)),
                                ),
                            )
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
                                            .child("Rooms by the water"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(album_length_of(&TRACKS)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .role(Role::List)
                                    .children(TRACKS.into_iter().enumerate().map(
                                        |(index, track)| {
                                            div().id(track.id).child(
                                                TrackRow::new(playlist, track).number(index + 1),
                                            )
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1().px_2())
                                    .child(
                                        MediaSeekBar::new()
                                            .player(player)
                                            .label(format!("Seek in {}", track.title)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().justify_between())
                                            .child(
                                                MediaClock::new()
                                                    .player(player)
                                                    .reading(ClockReading::Elapsed),
                                            )
                                            .child(
                                                MediaClock::new()
                                                    .player(player)
                                                    .reading(ClockReading::Duration),
                                            ),
                                    )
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
                                            .child(Transport::new(playlist))
                                            .child(VolumeControl::new().player(player)),
                                    ),
                            ),
                    ),
            )
    }
}
