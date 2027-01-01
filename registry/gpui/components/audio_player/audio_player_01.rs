use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaFailure, MediaSeekBar, MuteButton,
    PlayButton, SkipButton, use_media_player,
};

use super::parts::cover_art::CoverArt;
use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look, options_of};

const TRACK: Track = TRACKS[0];

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .max_w_96()
        .flex_col()
        .gap_2()
        .p_3()
}

const BACK: f64 = -10_000.0;

pub struct AudioPlayer01 {
    key: Key,
}

component!(AudioPlayer01);
ndekoui_gpui::default_new!(AudioPlayer01);

#[allow(dead_code)]
impl AudioPlayer01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(TRACK));
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Low tide by Marlow Quay")
            .child(
                MediaControls::new()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(CoverArt::new(TRACK.cover).look(Look::new().size(rems(3.5))))
                            .child(TrackLabel::new(TRACK).look(Look::new().flex_1()))
                            .child(PlayButton::new().player(player)),
                    )
                    .child(MediaSeekBar::new().player(player).label("Seek in Low tide"))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                MediaClock::new()
                                    .look(Look::new().w_10())
                                    .player(player)
                                    .reading(ClockReading::Elapsed),
                            )
                            .child(
                                div()
                                    .look(Look::new().mx_auto().flex().items_center().gap_1())
                                    .child(SkipButton::new().player(player).distance(BACK))
                                    .child(MuteButton::new().player(player))
                                    .child(SkipButton::new().player(player)),
                            )
                            .child(
                                MediaClock::new()
                                    .look(Look::new().w_10().text_right())
                                    .player(player)
                                    .reading(ClockReading::Remaining),
                            ),
                    ),
            )
            .child(MediaFailure::new().player(player))
    }
}
