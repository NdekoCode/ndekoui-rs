use ndekoui_gpui::icons::{SkipBackIcon, SkipForwardIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{MediaPlayer, PlayButton, use_media_player};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::tracks::{Track, options_of};

const RESTART_AFTER: f64 = 3_000.0;

fn transport_look() -> Look {
    Look::new().flex().items_center().justify_center().gap_1p5()
}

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
        let current = self.current;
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

#[track_caller]
pub fn use_playlist(
    window: &mut Window,
    cx: &mut App,
    tracks: &'static [Track],
    first: Track,
) -> Playlist {
    let player = use_media_player(window, cx, options_of(first));
    let order = use_signal(window, cx, || tracks.to_vec());
    let current = use_signal(window, cx, || first);
    let playlist = Playlist {
        player,
        order,
        current,
    };
    use_effect(window, cx, {
        let playlist = playlist.clone();
        move || {
            if player.has_ended() {
                playlist.step(1);
            }
        }
    });
    playlist
}

pub struct Transport {
    key: Key,
    playlist: Playlist,
}

component!(Transport);

#[allow(dead_code)]
impl Transport {
    #[track_caller]
    pub fn new(playlist: Playlist) -> Self {
        Self {
            key: Key::here(),
            playlist,
        }
    }
}

impl RenderOnce for Transport {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { playlist, .. } = self;

        let is_last = !playlist.has_neighbour(1);
        div()
            .look(transport_look())
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Previous track")
                    .title("Previous track")
                    .on_click({
                        let playlist = playlist.clone();
                        move |_| playlist.go_back()
                    })
                    .child(SkipBackIcon::new()),
            )
            .child(PlayButton::new().player(playlist.player))
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .disabled(is_last)
                    .aria_label("Next track")
                    .title("Next track")
                    .on_click(move |_| playlist.step(1))
                    .child(SkipForwardIcon::new()),
            )
    }
}
