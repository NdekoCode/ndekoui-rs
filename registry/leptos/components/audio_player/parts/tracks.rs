use super::cover_art::Cover;
use crate::components::ui::audio_player::MediaOptions;
use leptos::prelude::*;
use ndekoui_leptos::cn;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LABEL: &str = "min-w-0 text-start";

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

#[component]
pub fn TrackLabel(
    #[prop(into)] track: Signal<Track>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[LABEL, &extra])
    };
    view! {
        <div class=classes>
            <p class="truncate text-sm font-medium">{move || track.get().title}</p>
            <p class="text-muted-foreground truncate text-xs">{move || track.get().artist}</p>
        </div>
    }
}
