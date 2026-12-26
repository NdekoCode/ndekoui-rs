use super::tracks::{Track, options_of};
use crate::components::ui::audio_player::{MediaPlayer, PlayButton, use_media_player};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SkipBackIcon, SkipForwardIcon};

const RESTART_AFTER: f64 = 3_000.0;

const TRANSPORT: &str = "flex items-center justify-center gap-1.5";

pub fn neighbour_in(order: &[Track], current: Track, offset: isize) -> Option<Track> {
    let index = order.iter().position(|track| track.id == current.id)?;
    let next = index.checked_add_signed(offset)?;
    order.get(next).copied()
}

#[derive(Clone, Copy, PartialEq)]
pub struct Playlist {
    pub player: MediaPlayer,
    pub order: Signal<Vec<Track>>,
    pub current: Signal<Track>,
}

impl Playlist {
    pub fn track(self) -> Track {
        *self.current.read()
    }

    pub fn is_current(self, track: Track) -> bool {
        self.track().id == track.id
    }

    pub fn pick(self, track: Track) {
        let current = *self.current.peek();
        if current.id == track.id {
            self.player.toggle();
            return;
        }
        self.start(track);
    }

    pub fn start(self, track: Track) {
        let mut current = self.current;
        current.set(track);
        self.player.load(options_of(track));
        self.player.play();
    }

    pub fn has_neighbour(self, offset: isize) -> bool {
        let order = self.order.read();
        neighbour_in(&order, self.track(), offset).is_some()
    }

    pub fn step(self, offset: isize) {
        let current = *self.current.peek();
        let next = neighbour_in(&self.order.peek(), current, offset);
        if let Some(next) = next {
            self.start(next);
        }
    }

    pub fn go_back(self) {
        let position = *self.player.position.peek();
        let is_first = !self.has_neighbour(-1);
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
    let order = use_signal(|| tracks.to_vec());
    let current = use_signal(|| first);
    let playlist = Playlist {
        player,
        order,
        current,
    };
    use_effect(move || {
        if player.has_ended() {
            playlist.step(1);
        }
    });
    playlist
}

#[component]
pub fn Transport(playlist: Playlist) -> Element {
    let is_last = !playlist.has_neighbour(1);
    rsx! {
        div { class: TRANSPORT,
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                "aria-label": "Previous track",
                title: "Previous track",
                onclick: move |_| playlist.go_back(),
                SkipBackIcon {}
            }
            PlayButton { player: playlist.player }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                disabled: is_last,
                "aria-label": "Next track",
                title: "Next track",
                onclick: move |_| playlist.step(1),
                SkipForwardIcon {}
            }
        }
    }
}
