use leptos::html::Audio;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys::HtmlAudioElement;
use leptos::web_sys::js_sys::futures::JsFuture;

use super::store::Store;

const FULL_VOLUME: f64 = 100.0;

const SONGS: [&str; 6] = [
    "/audio/harbour-light.m4a",
    "/audio/low-tide.m4a",
    "/audio/paper-lanterns.m4a",
    "/audio/orchard-in-march.m4a",
    "/audio/salt-road.m4a",
    "/audio/seven-chimneys.m4a",
];

fn song_of(track: u32) -> &'static str {
    let index = track as usize % SONGS.len();
    SONGS[index]
}

fn place(audio: &HtmlAudioElement, elapsed: f64) {
    let length = audio.duration();
    if length.is_finite() {
        audio.set_current_time(elapsed % length);
    }
}

fn start(audio: &HtmlAudioElement) {
    let Ok(playback) = audio.play() else {
        return;
    };
    spawn_local(async move {
        let _ = JsFuture::from(playback).await;
    });
}

fn follow(audio: &HtmlAudioElement, is_playing: bool) {
    if is_playing {
        start(audio);
        return;
    }
    let _ = audio.pause();
}

/// Plays the song under the clock of the page, which goes on without the file.
#[component]
pub fn Sound(store: Store) -> impl IntoView {
    let audio_ref = NodeRef::<Audio>::new();
    let song = Memo::new(move |_| {
        let track = store.with(|player| player.playing());
        track.map(|track| song_of(track.id))
    });
    let is_playing = Memo::new(move |_| store.with(|player| player.is_playing));
    let jumps = Memo::new(move |_| store.with(|player| player.jumps));
    let volume = Memo::new(move |_| store.with(|player| player.heard_volume()));
    let elapsed = move || store.with_untracked(|player| player.elapsed);

    Effect::new(move |_| {
        let _ = jumps.get();
        if let Some(audio) = audio_ref.get() {
            place(&audio, elapsed());
        }
    });
    Effect::new(move |_| {
        let is_playing = is_playing.get();
        if let Some(audio) = audio_ref.get() {
            follow(&audio, is_playing);
        }
    });
    Effect::new(move |_| {
        let volume = volume.get();
        if let Some(audio) = audio_ref.get() {
            audio.set_volume(volume / FULL_VOLUME);
        }
    });
    let settle = move |_| {
        if let Some(audio) = audio_ref.get_untracked() {
            place(&audio, elapsed());
            follow(&audio, is_playing.get_untracked());
        }
    };

    view! {
        <audio
            node_ref=audio_ref
            src=move || song.get()
            loop=true
            preload="metadata"
            class="hidden"
            on:loadedmetadata=settle
        ></audio>
    }
}
