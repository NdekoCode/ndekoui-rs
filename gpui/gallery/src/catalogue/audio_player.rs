use gpui::IntoElement;

use crate::components::audio_player::audio_player_01::AudioPlayer01;
use crate::components::audio_player::audio_player_02::AudioPlayer02;
use crate::components::audio_player::audio_player_03::AudioPlayer03;
use crate::components::audio_player::audio_player_04::AudioPlayer04;
use crate::components::audio_player::audio_player_05::AudioPlayer05;
use crate::components::audio_player::audio_player_06::AudioPlayer06;
use crate::components::audio_player::audio_player_07::AudioPlayer07;
use crate::components::audio_player::audio_player_08::AudioPlayer08;
use crate::components::audio_player::audio_player_09::AudioPlayer09;
use crate::components::audio_player::audio_player_10::AudioPlayer10;
use crate::components::audio_player::audio_player_11::AudioPlayer11;
use crate::components::audio_player::audio_player_12::AudioPlayer12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "audio-player-01",
        frame: Frame::Compact,
        draw: || AudioPlayer01::new().into_any_element(),
    },
    Page {
        name: "audio-player-02",
        frame: Frame::Wide,
        draw: || AudioPlayer02::new().into_any_element(),
    },
    Page {
        name: "audio-player-03",
        frame: Frame::Wide,
        draw: || AudioPlayer03::new().into_any_element(),
    },
    Page {
        name: "audio-player-04",
        frame: Frame::Compact,
        draw: || AudioPlayer04::new().into_any_element(),
    },
    Page {
        name: "audio-player-05",
        frame: Frame::Compact,
        draw: || AudioPlayer05::new().into_any_element(),
    },
    Page {
        name: "audio-player-06",
        frame: Frame::Compact,
        draw: || AudioPlayer06::new().into_any_element(),
    },
    Page {
        name: "audio-player-07",
        frame: Frame::Compact,
        draw: || AudioPlayer07::new().into_any_element(),
    },
    Page {
        name: "audio-player-08",
        frame: Frame::Compact,
        draw: || AudioPlayer08::new().into_any_element(),
    },
    Page {
        name: "audio-player-09",
        frame: Frame::Wide,
        draw: || AudioPlayer09::new().into_any_element(),
    },
    Page {
        name: "audio-player-10",
        frame: Frame::Compact,
        draw: || AudioPlayer10::new().into_any_element(),
    },
    Page {
        name: "audio-player-11",
        frame: Frame::Compact,
        draw: || AudioPlayer11::new().into_any_element(),
    },
    Page {
        name: "audio-player-12",
        frame: Frame::Compact,
        draw: || AudioPlayer12::new().into_any_element(),
    },
];
