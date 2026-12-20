//! The two columns of ndekoui's Infinite slider page, as
//! `app/docs/infinite-slider/infinite-slider-vertical.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::HeadphonesIcon;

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

struct Playlist {
    title: &'static str,
    tracks: u32,
}

const TILE: &str = "flex aspect-square w-[120px] flex-col justify-between rounded-lg p-2.5";

const GEM: &str = "gem-plate grid size-7 place-items-center rounded-md";

#[component]
fn PlaylistTile(playlist: &'static Playlist, index: usize) -> impl IntoView {
    let tone = &TONES[index % TONES.len()];
    let tracks = playlist.tracks;

    view! {
        <div class=cn(&[TILE, tone.tile])>
            <span class=cn(&[GEM, tone.gem])>
                <HeadphonesIcon class="size-3.5" />
            </span>
            <span class="flex flex-col">
                <span class="text-foreground text-xs font-medium">{playlist.title}</span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {format!("{tracks} tracks")}
                </span>
            </span>
        </div>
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

fn column_view(playlists: &'static [Playlist], first_tone: usize) -> impl IntoView {
    let tiles = playlists.iter().enumerate().map(move |(index, playlist)| {
        let tone_index = index + first_tone;
        view! { <PlaylistTile playlist=playlist index=tone_index /> }
    });
    tiles.collect_view()
}

#[component]
pub fn InfiniteSliderVertical() -> impl IntoView {
    view! {
        <div class="flex h-[350px] space-x-4">
            <InfiniteSlider direction=InfiniteSliderDirection::Vertical>
                {column_view(&FIRST_COLUMN, 0)}
            </InfiniteSlider>
            <InfiniteSlider direction=InfiniteSliderDirection::Vertical reverse=true>
                {column_view(&SECOND_COLUMN, SECOND_COLUMN_TONE)}
            </InfiniteSlider>
        </div>
    }
}
