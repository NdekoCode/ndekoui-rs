use ndekoui_gpui::icons::HeadphonesIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::infinite_slider::{InfiniteSlider, InfiniteSliderDirection};

#[derive(Clone)]
struct Tone {
    tile: fn() -> Look,
    gem: fn() -> Look,
}

const TONES: [Tone; 5] = [
    Tone {
        tile: || Look::new().bg(theme().primary.opacity(0.1)),
        gem: || Look::new().var("gem", theme().primary),
    },
    Tone {
        tile: || Look::new().bg(theme().success.opacity(0.1)),
        gem: || Look::new().var("gem", theme().success),
    },
    Tone {
        tile: || Look::new().bg(theme().warning.opacity(0.1)),
        gem: || Look::new().var("gem", theme().warning),
    },
    Tone {
        tile: || Look::new().bg(theme().info.opacity(0.1)),
        gem: || Look::new().var("gem", theme().info),
    },
    Tone {
        tile: || Look::new().bg(theme().foreground.opacity(0.04)),
        gem: || Look::new().var("gem", theme().muted_foreground),
    },
];

#[derive(PartialEq, Clone)]
struct Playlist {
    title: &'static str,
    tracks: u32,
}

fn tile_look() -> Look {
    Look::new()
        .flex()
        .aspect_square()
        .w(px(120.0))
        .flex_col()
        .justify_between()
        .rounded(theme().radius_lg)
        .p_2p5()
}

fn gem_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .size_7()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

struct PlaylistTile {
    key: Key,
    playlist: &'static Playlist,
    index: usize,
}

component!(PlaylistTile);

impl PlaylistTile {
    #[track_caller]
    pub fn new(playlist: &'static Playlist) -> Self {
        Self {
            key: Key::here(),
            playlist,
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for PlaylistTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            playlist, index, ..
        } = self;

        let tone = &TONES[index % TONES.len()];

        div()
            .look(cn([tile_look(), (tone.tile)()]))
            .child(
                div()
                    .look(cn([gem_look(), (tone.gem)()]))
                    .child(HeadphonesIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(playlist.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{} tracks", playlist.tracks)),
                    ),
            )
    }
}

const FIRST_COLUMN: [Playlist; 6] = [
    Playlist {
        title: "Deep focus",
        tracks: 42,
    },
    Playlist {
        title: "Morning run",
        tracks: 28,
    },
    Playlist {
        title: "Rainy commute",
        tracks: 35,
    },
    Playlist {
        title: "Sunday kitchen",
        tracks: 19,
    },
    Playlist {
        title: "Late night drive",
        tracks: 31,
    },
    Playlist {
        title: "Study hall",
        tracks: 54,
    },
];

const SECOND_COLUMN: [Playlist; 6] = [
    Playlist {
        title: "Garden hours",
        tracks: 23,
    },
    Playlist {
        title: "Long flight",
        tracks: 61,
    },
    Playlist {
        title: "Coffee shop",
        tracks: 37,
    },
    Playlist {
        title: "Warm up",
        tracks: 16,
    },
    Playlist {
        title: "Wind down",
        tracks: 26,
    },
    Playlist {
        title: "Road trip",
        tracks: 48,
    },
];

const SECOND_COLUMN_TONE: usize = 2;

pub struct InfiniteSliderVertical {
    key: Key,
}

component!(InfiniteSliderVertical);
ndekoui_gpui::default_new!(InfiniteSliderVertical);

#[allow(dead_code)]
impl InfiniteSliderVertical {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InfiniteSliderVertical {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().h(px(350.0)).gap_x_4())
            .child(
                InfiniteSlider::new()
                    .direction(InfiniteSliderDirection::Vertical)
                    .children(FIRST_COLUMN.iter().enumerate().map(|(index, playlist)| {
                        PlaylistTile::new(playlist).key(playlist.title).index(index)
                    })),
            )
            .child(
                InfiniteSlider::new()
                    .direction(InfiniteSliderDirection::Vertical)
                    .reverse(true)
                    .children(SECOND_COLUMN.iter().enumerate().map(|(index, playlist)| {
                        PlaylistTile::new(playlist)
                            .key(playlist.title)
                            .index(index + SECOND_COLUMN_TONE)
                    })),
            )
    }
}
