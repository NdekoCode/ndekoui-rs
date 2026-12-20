//! The two columns of ndekoui's Infinite slider page, as
//! `app/docs/infinite-slider/infinite-slider-vertical.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::HeadphonesIcon;

use crate::components::core::infinite_slider::{InfiniteSlider, InfiniteSliderDirection};

struct Tone {
    tile: &'static str,
    gem: &'static str,
}

const TONES: [Tone; 5] = [
    Tone {
        tile: "bg-primary/10",
        gem: "[--gem:var(--primary)]",
    },
    Tone {
        tile: "bg-success/10",
        gem: "[--gem:var(--success)]",
    },
    Tone {
        tile: "bg-warning/10",
        gem: "[--gem:var(--warning)]",
    },
    Tone {
        tile: "bg-info/10",
        gem: "[--gem:var(--info)]",
    },
    Tone {
        tile: "bg-foreground/[0.04]",
        gem: "[--gem:var(--muted-foreground)]",
    },
];

#[derive(PartialEq)]
struct Playlist {
    title: &'static str,
    tracks: u32,
}

const TILE: &str = "flex aspect-square w-[120px] flex-col justify-between rounded-lg p-2.5";

const GEM: &str = "gem-plate grid size-7 place-items-center rounded-md";

#[component]
fn PlaylistTile(playlist: &'static Playlist, index: usize) -> Element {
    let tone = &TONES[index % TONES.len()];

    rsx! {
        div { class: cn(&[TILE, tone.tile]),
            span { class: cn(&[GEM, tone.gem]),
                HeadphonesIcon { class: "size-3.5" }
            }
            span { class: "flex flex-col",
                span { class: "text-foreground text-xs font-medium", {playlist.title} }
                span { class: "text-muted-foreground text-xs tabular-nums", "{playlist.tracks} tracks" }
            }
        }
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

/// The second column starts on another colour than the first.
const SECOND_COLUMN_TONE: usize = 2;

#[component]
pub fn InfiniteSliderVertical() -> Element {
    rsx! {
        div { class: "flex h-[350px] space-x-4",
            InfiniteSlider { direction: InfiniteSliderDirection::Vertical,
                for (index , playlist) in FIRST_COLUMN.iter().enumerate() {
                    PlaylistTile { key: "{playlist.title}", playlist, index }
                }
            }
            InfiniteSlider { direction: InfiniteSliderDirection::Vertical, reverse: true,
                for (index , playlist) in SECOND_COLUMN.iter().enumerate() {
                    PlaylistTile {
                        key: "{playlist.title}",
                        playlist,
                        index: index + SECOND_COLUMN_TONE,
                    }
                }
            }
        }
    }
}
