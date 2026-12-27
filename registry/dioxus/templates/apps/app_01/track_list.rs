use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    DiscIcon, EllipsisIcon, ListIcon, PlayIcon, PlaylistIcon, PlusIcon, TrashIcon,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::level_bars::LevelBars;

use super::data::{Track, album_of};
use super::model::{Page, clock_of};
use super::parts::LikeButton;
use super::store::{Store, act};

const ROW: &str = "group/row relative flex items-center gap-1 rounded-lg pe-1 transition-colors duration-150 hover:bg-foreground/[0.04] focus-within:bg-foreground/[0.04] data-current:bg-primary/[0.07]";

const PLAY: &str = "flex min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-lg px-2 py-1.5 text-start outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn title_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-primary-ink";
    }
    "text-foreground"
}

fn add_to(store: Store, id: u32, name: &str, track: &'static Track) {
    let mut is_added = false;
    act(store, |player| {
        is_added = player.add_to_playlist(id, track.id);
    });
    if is_added {
        toast::success(format!("Added to {name}"), ToastOptions::new());
        return;
    }
    toast::message(format!("Already in {name}"), ToastOptions::new());
}

#[component]
fn TrackMenu(store: Store, track: &'static Track, playlist: Option<u32>) -> Element {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let choices: Vec<(u32, String)> = store
        .read()
        .playlists
        .iter()
        .map(|playlist| (playlist.id, playlist.name.clone()))
        .collect();
    let play_next = move |_| {
        act(store, |player| player.queue_next(track.id));
        toast::message(format!("{} plays next", track.title), ToastOptions::new());
    };
    let play_last = move |_| {
        act(store, |player| player.queue_last(track.id));
        toast::message(
            format!("{} added to the queue", track.title),
            ToastOptions::new(),
        );
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: cn(&[&trigger, "text-muted-foreground rounded-full"]),
                aria_label: "More for {track.title}",
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "w-52",
                DropdownMenuItem { onclick: play_next,
                    ListIcon {}
                    "Play next"
                }
                DropdownMenuItem { onclick: play_last,
                    PlaylistIcon {}
                    "Add to queue"
                }
                if !choices.is_empty() {
                    DropdownMenuSub {
                        DropdownMenuSubTrigger {
                            PlusIcon {}
                            "Add to playlist"
                        }
                        DropdownMenuSubContent {
                            for (id, name) in choices.clone() {
                                DropdownMenuItem {
                                    key: "{id}",
                                    onclick: {
                                        let name = name.clone();
                                        move |_| add_to(store, id, &name, track)
                                    },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { onclick: move |_| act(store, |player| player.go(Page::Album(track.album))),
                    DiscIcon {}
                    "Go to album"
                }
                if let Some(id) = playlist {
                    DropdownMenuItem { onclick: move |_| act(store, |player| player.remove_from_playlist(id, track.id)),
                        TrashIcon {}
                        "Remove from playlist"
                    }
                }
            }
        }
    }
}

#[component]
fn TrackMark(number: usize, is_current: bool, is_playing: bool) -> Element {
    rsx! {
        span { class: "text-muted-foreground grid w-6 shrink-0 place-items-center text-xs tabular-nums [&>*]:col-start-1 [&>*]:row-start-1",
            if is_current {
                LevelBars { is_active: is_playing, count: 3, class: "h-3 gap-0.5" }
            } else {
                span { class: "transition-opacity duration-150 group-hover/row:opacity-0 group-focus-within/row:opacity-0",
                    "{number}"
                }
                PlayIcon { class: "text-foreground size-3.5 opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100" }
            }
        }
    }
}

#[component]
pub fn TrackList(
    store: Store,
    tracks: Vec<&'static Track>,
    playlist: Option<u32>,
    #[props(default)] shows_album: bool,
) -> Element {
    let player = store.read();
    let is_playing = player.is_playing;
    let ids: Vec<u32> = tracks.iter().map(|track| track.id).collect();
    let press = move |ids: &[u32], index: usize| {
        let track = ids[index];
        act(store, |player| {
            if player.is_current_track(track) {
                player.toggle();
                return;
            }
            player.play_from(ids, index);
        });
    };
    rsx! {
        ol { class: "flex flex-col gap-px",
            for (index, track) in tracks.iter().copied().enumerate() {
                li {
                    key: "{track.id}",
                    class: ROW,
                    "data-current": player.is_current_track(track.id).then_some("true"),
                    button {
                        r#type: "button",
                        class: PLAY,
                        onclick: {
                            let ids = ids.clone();
                            move |_| press(&ids, index)
                        },
                        TrackMark {
                            number: index + 1,
                            is_current: player.is_current_track(track.id),
                            is_playing,
                        }
                        span { class: "flex min-w-0 flex-1 flex-col",
                            span { class: cn(&["truncate text-[13px] font-medium", title_tone_of(player.is_current_track(track.id))]),
                                "{track.title}"
                            }
                            span { class: "text-muted-foreground truncate text-xs",
                                "{album_of(track.album).artist}"
                            }
                        }
                        if shows_album {
                            span { class: "text-muted-foreground hidden w-40 truncate text-xs @3xl/page:block",
                                "{album_of(track.album).title}"
                            }
                        }
                    }
                    LikeButton { store, track }
                    span { class: "text-muted-foreground w-10 text-end text-xs tabular-nums",
                        {clock_of(f64::from(track.seconds))}
                    }
                    TrackMenu { store, track, playlist }
                }
            }
        }
    }
}
