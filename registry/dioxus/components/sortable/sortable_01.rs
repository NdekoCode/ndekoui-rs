use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MusicIcon, XIcon};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::sortable::Sortable;

const CARD: &str =
    "bg-background hairline-ring ring-border w-full min-w-0 max-w-md rounded-2xl p-1";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Song {
    title: &'static str,
    artist: &'static str,
    seconds: u32,
}

const SONGS: [Song; 5] = [
    Song {
        title: "Slow Ferry Home",
        artist: "Quiet Ferries",
        seconds: 221,
    },
    Song {
        title: "Marigold Street",
        artist: "Ode Marrow",
        seconds: 194,
    },
    Song {
        title: "Nine Small Rooms",
        artist: "The Slow Lifts",
        seconds: 263,
    },
    Song {
        title: "Salt on the Window",
        artist: "Ines Calder",
        seconds: 178,
    },
    Song {
        title: "Last Train to Vellin",
        artist: "Quiet Ferries",
        seconds: 305,
    },
];

fn clock_of(seconds: u32) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

fn summary_of(songs: &[Song]) -> String {
    let count = count_of(songs.len(), "song", None);
    let seconds: u32 = songs.iter().map(|song| song.seconds).sum();
    format!("{count}, {}", clock_of(seconds))
}

fn next_text_of(songs: &[Song]) -> String {
    let Some(song) = songs.first() else {
        return "Nothing plays next".to_string();
    };
    format!("Next: {}", song.title)
}

fn without(songs: &[Song], title: &str) -> Vec<Song> {
    let kept = songs.iter().filter(|song| song.title != title);
    kept.copied().collect()
}

#[component]
pub fn Sortable01() -> Element {
    let mut songs = use_signal(|| SONGS.to_vec());
    let mut remove = move |song: Song| {
        let before = songs.cloned();
        songs.set(without(&before, song.title));
        let undo = ToastAction::new("Undo", move |_| {
            let mut songs = songs;
            songs.set(before.clone());
        });
        toast::message(
            format!("{} left the queue", song.title),
            ToastOptions::new().action(undo),
        );
    };
    let is_empty = songs.read().is_empty();
    let summary = summary_of(&songs.read());
    let next_text = next_text_of(&songs.read());
    rsx! {
        section { aria_label: "Queue", class: CARD,
            div { class: "flex items-baseline justify-between gap-3 px-3 py-2.5",
                h3 { class: "min-w-0 truncate text-sm font-medium", "{next_text}" }
                p { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{summary}" }
            }
            if is_empty {
                EmptyState {
                    title: "The queue is empty",
                    description: "The music stops after this song.",
                    icon: rsx! {
                        MusicIcon {}
                    },
                    Button { variant: ButtonVariant::Outline, onclick: move |_| songs.set(SONGS.to_vec()),
                        "Bring the songs back"
                    }
                }
            }
            Sortable {
                items: songs(),
                aria_label: "Songs that play next",
                has_handle: true,
                class: "gap-1",
                on_reorder: move |next: Vec<Song>| songs.set(next),
                get_key: move |song: Song| song.title.to_string(),
                get_label: move |song: Song| song.title.to_string(),
                render_item: move |song: Song| rsx! {
                    div { class: "flex min-w-0 flex-1 items-center gap-3 py-2 pe-2",
                        MeshTile { seed: song.title, class: "size-9 shrink-0 rounded-md" }
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-[13px] font-medium", "{song.title}" }
                            p { class: "text-muted-foreground truncate text-xs", "{song.artist}" }
                        }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{clock_of(song.seconds)}" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Remove {song.title}",
                            onclick: move |_| remove(song),
                            XIcon {}
                        }
                    }
                },
            }
        }
    }
}
