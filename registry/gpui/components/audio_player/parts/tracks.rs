use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::MediaOptions;

use super::cover_art::Cover;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn label_look() -> Look {
    Look::new().min_w_0().text_left()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub id: &'static str,
    pub title: &'static str,
    pub artist: &'static str,
    pub src: &'static str,
    pub duration: f64,
    pub cover: Cover,
}

pub const TRACKS: [Track; 6] = [
    Track {
        id: "low-tide",
        title: "Low tide",
        artist: "Marlow Quay",
        src: "/audio/low-tide.m4a",
        duration: 212_000.0,
        cover: Cover::Horizon,
    },
    Track {
        id: "paper-lanterns",
        title: "Paper lanterns",
        artist: "Ines Okafor",
        src: "/audio/paper-lanterns.m4a",
        duration: 179_000.0,
        cover: Cover::Rings,
    },
    Track {
        id: "salt-road",
        title: "Salt road",
        artist: "The Quiet Sums",
        src: "/audio/salt-road.m4a",
        duration: 246_000.0,
        cover: Cover::Dunes,
    },
    Track {
        id: "harbour-light",
        title: "Harbour light",
        artist: "Marlow Quay",
        src: "/audio/harbour-light.m4a",
        duration: 198_000.0,
        cover: Cover::Harbour,
    },
    Track {
        id: "seven-chimneys",
        title: "Seven chimneys",
        artist: "Tomas Verrill",
        src: "/audio/seven-chimneys.m4a",
        duration: 170_000.0,
        cover: Cover::Columns,
    },
    Track {
        id: "orchard-in-march",
        title: "Orchard in March",
        artist: "Ines Okafor",
        src: "/audio/orchard-in-march.m4a",
        duration: 172_000.0,
        cover: Cover::Orchard,
    },
];

pub fn options_of(track: Track) -> MediaOptions {
    MediaOptions::source(track.src).or_silent(track.duration)
}

pub struct TrackLabel {
    key: Key,
    track: Track,
    look: Option<Look>,
}

component!(TrackLabel);

#[allow(dead_code)]
impl TrackLabel {
    #[track_caller]
    pub fn new(track: Track) -> Self {
        Self {
            key: Key::here(),
            track,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TrackLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { track, look, .. } = self;

        let extra = look.unwrap_or_default();
        div()
            .look(cn([label_look(), extra]))
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(track.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(track.artist),
            )
    }
}
