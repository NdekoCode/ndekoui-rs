use ndekoui_gpui::icons::RepeatIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, PlayButton, SpeedButton, VolumeControl,
    use_media_player,
};
use crate::components::ui::toggle::{Toggle, ToggleSize};
use crate::components::ui::waveform::{Waveform, sketched_samples};

use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look, options_of};

const TRACK: Track = TRACKS[2];

fn root_look() -> Look {
    Look::new().container().w_full().max_w(rems(42.0)).p_4()
}

const BAR_COUNT: usize = 96;

const SEED: f64 = 4.0;

pub struct AudioPlayer02 {
    key: Key,
}

component!(AudioPlayer02);
ndekoui_gpui::default_new!(AudioPlayer02);

#[allow(dead_code)]
impl AudioPlayer02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(TRACK));
        let samples = use_hook(window, cx, || sketched_samples(BAR_COUNT, SEED));
        let is_looping = *player.is_looping.read();
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Salt road by The Quiet Sums")
            .child(
                MediaControls::new()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(PlayButton::new().player(player))
                            .child(TrackLabel::new(TRACK).look(Look::new().flex_1()))
                            .child(MediaClock::new().player(player)),
                    )
                    .child(
                        Waveform::new()
                            .look(Look::new().h_16())
                            .samples(samples)
                            .position(player.position())
                            .duration(player.duration())
                            .on_seek({
                                let player = player.clone();
                                move |target| player.seek(target)
                            })
                            .label("Seek in Salt road"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                Toggle::new()
                                    .size(ToggleSize::Sm)
                                    .pressed(is_looping)
                                    .on_pressed_change({
                                        let player = player.clone();
                                        move |next| player.set_looping(next)
                                    })
                                    .aria_label("Repeat this track")
                                    .title("Repeat this track")
                                    .child(RepeatIcon::new()),
                            )
                            .child(SpeedButton::new().player(player))
                            .child(
                                VolumeControl::new()
                                    .look(Look::new().ml_auto())
                                    .player(player),
                            ),
                    ),
            )
    }
}
