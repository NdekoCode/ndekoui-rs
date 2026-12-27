use super::parts::cover_art::CoverArt;
use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel};
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, MediaSeekBar, PlayButton,
    use_media_player,
};
use leptos::prelude::*;
use ndekoui_leptos::cn;

const TRACK: Track = TRACKS[3];

const DURATION: f64 = 48_000.0;

const SOUND: &str = "/audio/harbour-light-short.m4a";

const ROOT: &str = "w-full max-w-md overflow-hidden";

const LINES: [(f64, &str); 11] = [
    (0.0, "Leave the kettle, leave the light"),
    (4_200.0, "Boats are talking in the bay"),
    (8_600.0, "Somebody has painted white"),
    (12_900.0, "Every hour of the day"),
    (17_400.0, "Harbour light, harbour light"),
    (21_000.0, "Keep a chair for me tonight"),
    (25_300.0, "I have walked the longer road"),
    (29_800.0, "With the weather in my coat"),
    (34_100.0, "Carried more than I was owed"),
    (38_500.0, "Set it down inside a boat"),
    (43_000.0, "Harbour light, harbour light"),
];

const LINE_HEIGHT: usize = 40;

const REACH: usize = 2;

const WINDOW: &str = "relative h-50 overflow-hidden mask-y-from-70%";

const LYRICS: &str = "pt-20 transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const LINE: &str = "focus-visible:ring-ring/25 flex h-10 w-full items-center rounded-md px-4 text-start text-base font-medium outline-none transition-opacity duration-200 focus-visible:ring-[3px] focus-visible:ring-inset sm:text-lg";

fn line_index_at(position: f64) -> usize {
    let index = LINES.iter().rposition(|(start, _)| *start <= position);
    index.unwrap_or_default()
}

fn lyrics_style_of(current: usize) -> String {
    let offset = current * LINE_HEIGHT;
    format!("transform:translateY(-{offset}px)")
}

fn line_tone_of(index: usize, current: usize) -> &'static str {
    if index == current {
        return "opacity-100";
    }
    if index < current {
        return "opacity-60 hover:opacity-80";
    }
    "opacity-70 hover:opacity-90"
}

fn is_out_of_reach(index: usize, current: usize) -> bool {
    index.abs_diff(current) > REACH
}

#[component]
pub fn AudioPlayer07() -> impl IntoView {
    let player = use_media_player(MediaOptions::source(SOUND).or_silent(DURATION));
    let current = Memo::new(move |_| line_index_at(player.position()));
    let sing_from = move |start: f64| {
        player.seek(start);
        player.play();
    };
    let line = move |(index, (start, text)): (usize, (f64, &'static str))| {
        let is_current = move || index == current.get();
        view! {
            <li>
                <button
                    type="button"
                    class=move || cn(&[LINE, line_tone_of(index, current.get())])
                    inert=move || is_out_of_reach(index, current.get())
                    aria-current=move || is_current().then_some("true")
                    on:click=move |_| sing_from(start)
                >
                    <span class="truncate">{text}</span>
                </button>
            </li>
        }
    };
    let lines = LINES.into_iter().enumerate().map(line).collect_view();
    view! {
        <AudioPlayer player=player label="Harbour light by Marlow Quay" class=cn(&[CARD, ROOT])>
            <MediaControls>
                <div class=WINDOW>
                    <ol
                        class=LYRICS
                        style=move || lyrics_style_of(current.get())
                        aria-label="Lyrics"
                    >
                        {lines}
                    </ol>
                </div>
                <div class="flex flex-col gap-1 p-3">
                    <MediaSeekBar player=player label="Seek in Harbour light" />
                    <div class="flex items-center gap-3">
                        <CoverArt cover=TRACK.cover class="size-10" />
                        <TrackLabel track=TRACK class="flex-1" />
                        <MediaClock player=player />
                        <PlayButton player=player />
                    </div>
                </div>
            </MediaControls>
        </AudioPlayer>
    }
}
