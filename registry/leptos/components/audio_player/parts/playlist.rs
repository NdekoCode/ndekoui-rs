use super::tracks::{Track, options_of};
use crate::components::ui::audio_player::{MediaPlayer, PlayButton, use_media_player};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{SkipBackIcon, SkipForwardIcon};

const RESTART_AFTER: f64 = 3_000.0;

const TRANSPORT: &str = "flex items-center justify-center gap-1.5";

pub fn neighbour_in(order: &[Track], current: Track, offset: isize) -> Option<Track> {
    let index = order.iter().position(|track| track.id == current.id)?;
    let next = index.checked_add_signed(offset)?;
    order.get(next).copied()
}

#[derive(Clone, Copy)]
pub struct Playlist {
    pub player: MediaPlayer,
    pub order: RwSignal<Vec<Track>>,
    pub current: RwSignal<Track>,
}

impl Playlist {
    pub fn track(self) -> Track {
        self.current.get()
    }

    pub fn is_current(self, track: Track) -> bool {
        self.track().id == track.id
    }

    pub fn pick(self, track: Track) {
        let current = self.current.get_untracked();
        if current.id == track.id {
            self.player.toggle();
            return;
        }
        self.start(track);
    }

    pub fn start(self, track: Track) {
        self.current.set(track);
        self.player.load(options_of(track));
        self.player.play();
    }

    pub fn has_neighbour(self, offset: isize) -> bool {
        let current = self.track();
        let next = self
            .order
            .with(|order| neighbour_in(order, current, offset));
        next.is_some()
    }

    pub fn step(self, offset: isize) {
        let current = self.current.get_untracked();
        let next = self
            .order
            .with_untracked(|order| neighbour_in(order, current, offset));
        if let Some(next) = next {
            self.start(next);
        }
    }

    pub fn go_back(self) {
        let position = self.player.position.get_untracked();
        let is_first = !untrack(|| self.has_neighbour(-1));
        let is_well_in = position > RESTART_AFTER;
        let should_restart = is_well_in || is_first;
        if should_restart {
            self.player.seek(0.0);
            return;
        }
        self.step(-1);
    }
}

pub fn use_playlist(tracks: &'static [Track], first: Track) -> Playlist {
    let player = use_media_player(options_of(first));
    let playlist = Playlist {
        player,
        order: RwSignal::new(tracks.to_vec()),
        current: RwSignal::new(first),
    };
    Effect::new(move |_| {
        if player.has_ended() {
            playlist.step(1);
        }
    });
    playlist
}

#[component]
pub fn Transport(playlist: Playlist) -> impl IntoView {
    let is_last = Signal::derive(move || !playlist.has_neighbour(1));
    view! {
        <div class=TRANSPORT>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                on_click=move |_: ev::MouseEvent| playlist.go_back()
                attr:aria-label="Previous track"
                attr:title="Previous track"
            >
                <SkipBackIcon />
            </Button>
            <PlayButton player=playlist.player />
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                disabled=is_last
                on_click=move |_: ev::MouseEvent| playlist.step(1)
                attr:aria-label="Next track"
                attr:title="Next track"
            >
                <SkipForwardIcon />
            </Button>
        </div>
    }
}
