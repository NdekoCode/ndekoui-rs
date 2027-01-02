use gpui::Role;
use ndekoui_gpui::icons::{MusicIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::sortable::Sortable;

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .rounded(theme().radius_2xl)
        .p_1()
}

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

pub struct Sortable01 {
    key: Key,
}

component!(Sortable01);
ndekoui_gpui::default_new!(Sortable01);

#[allow(dead_code)]
impl Sortable01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sortable01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let songs = use_signal(window, cx, || SONGS.to_vec());
        let remove = {
            let songs = songs.clone();
            move |song: Song| {
                let before = songs.cloned();
                songs.set(without(&before, song.title));
                let undo = ToastAction::new("Undo", {
                    let songs = songs.clone();
                    move |_| {
                        let songs = songs;
                        songs.set(before.clone());
                    }
                });
                toast::message(
                    format!("{} left the queue", song.title),
                    ToastOptions::new().action(undo),
                );
            }
        };
        let is_empty = songs.read().is_empty();
        let summary = summary_of(&songs.read());
        let next_text = next_text_of(&songs.read());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Queue")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .py_2p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(next_text),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(summary),
                    ),
            )
            .when(is_empty, |parent| {
                parent.child(
                    EmptyState::new()
                        .title("The queue is empty")
                        .description("The music stops after this song.")
                        .icon(MusicIcon::new().into_any_element())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let songs = songs.clone();
                                    move |_| songs.set(SONGS.to_vec())
                                })
                                .child("Bring the songs back"),
                        ),
                )
            })
            .child(
                Sortable::new()
                    .look(Look::new().gap_1())
                    .items(songs())
                    .aria_label("Songs that play next")
                    .has_handle(true)
                    .on_reorder(move |next: Vec<Song>| songs.set(next))
                    .get_key(move |song: Song| song.title.to_string())
                    .get_label(move |song: Song| song.title.to_string())
                    .render_item(move |song: Song| {
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_3()
                                    .py_2()
                                    .pr_2(),
                            )
                            .child(
                                MeshTile::new()
                                    .look(
                                        Look::new()
                                            .size_9()
                                            .flex_shrink_0()
                                            .rounded(theme().radius_md),
                                    )
                                    .seed(song.title),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(song.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(song.artist),
                                    ),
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
                                    .child(clock_of(song.seconds)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(format!("Remove {}", song.title))
                                    .on_click({
                                        let remove = remove.clone();
                                        move |_| remove(song)
                                    })
                                    .child(XIcon::new()),
                            )
                            .into_any_element()
                    }),
            )
    }
}
