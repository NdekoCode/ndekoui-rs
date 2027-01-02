use gpui::IntoElement;

use crate::components::video_player::video_player_01::VideoPlayer01;
use crate::components::video_player::video_player_02::VideoPlayer02;
use crate::components::video_player::video_player_03::VideoPlayer03;
use crate::components::video_player::video_player_04::VideoPlayer04;
use crate::components::video_player::video_player_05::VideoPlayer05;
use crate::components::video_player::video_player_06::VideoPlayer06;
use crate::components::video_player::video_player_07::VideoPlayer07;
use crate::components::video_player::video_player_08::VideoPlayer08;
use crate::components::video_player::video_player_09::VideoPlayer09;
use crate::components::video_player::video_player_10::VideoPlayer10;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "video-player-01",
        frame: Frame::Wide,
        draw: || VideoPlayer01::new().into_any_element(),
    },
    Page {
        name: "video-player-02",
        frame: Frame::Wide,
        draw: || VideoPlayer02::new().into_any_element(),
    },
    Page {
        name: "video-player-03",
        frame: Frame::Wide,
        draw: || VideoPlayer03::new().into_any_element(),
    },
    Page {
        name: "video-player-04",
        frame: Frame::Full,
        draw: || VideoPlayer04::new().into_any_element(),
    },
    Page {
        name: "video-player-05",
        frame: Frame::Compact,
        draw: || VideoPlayer05::new().into_any_element(),
    },
    Page {
        name: "video-player-06",
        frame: Frame::Full,
        draw: || VideoPlayer06::new().into_any_element(),
    },
    Page {
        name: "video-player-07",
        frame: Frame::Wide,
        draw: || VideoPlayer07::new().into_any_element(),
    },
    Page {
        name: "video-player-08",
        frame: Frame::Wide,
        draw: || VideoPlayer08::new().into_any_element(),
    },
    Page {
        name: "video-player-09",
        frame: Frame::Wide,
        draw: || VideoPlayer09::new().into_any_element(),
    },
    Page {
        name: "video-player-10",
        frame: Frame::Full,
        draw: || VideoPlayer10::new().into_any_element(),
    },
];
