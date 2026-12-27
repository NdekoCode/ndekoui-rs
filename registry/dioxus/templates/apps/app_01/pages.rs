use dioxus::prelude::*;
use ndekoui_dioxus::icons::{HeartIcon, MusicIcon, PauseIcon, PlayIcon, SearchIcon, TrashIcon};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{ALBUMS, Album, Track, album_of, album_tracks};
use super::model::{Page, length_of};
use super::parts::{EmptyNote, GlyphSwap};
use super::store::{Store, act};
use super::track_list::TrackList;

const PAGE: &str = "flex flex-col gap-6 p-4 @3xl/page:p-6";

const ALBUM_CARD: &str = "group/album flex w-full cursor-pointer flex-col gap-2.5 rounded-xl p-2 text-start outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn play_label_of(is_sounding: bool) -> &'static str {
    if is_sounding {
        return "Pause";
    }
    "Play"
}

fn holds_current(store: Store, tracks: &[&'static Track]) -> bool {
    let player = store.read();
    let Some(playing) = player.playing() else {
        return false;
    };
    tracks.iter().any(|track| track.id == playing.id)
}

#[component]
fn PlayAll(store: Store, tracks: Vec<&'static Track>) -> Element {
    let is_here = holds_current(store, &tracks);
    let is_sounding = is_here && store.read().is_playing;
    let ids: Vec<u32> = tracks.iter().map(|track| track.id).collect();
    let press = move |_| {
        act(store, |player| {
            if is_here {
                player.toggle();
                return;
            }
            player.play_from(&ids, 0);
        });
    };
    rsx! {
        Button { disabled: tracks.is_empty(), onclick: press,
            GlyphSwap {
                is_on: is_sounding,
                on: rsx! {
                    PauseIcon {}
                },
                off: rsx! {
                    PlayIcon {}
                },
            }
            {play_label_of(is_sounding)}
        }
    }
}

#[component]
fn PageHead(
    #[props(into)] kind: String,
    #[props(into)] title: String,
    #[props(into)] line: String,
    tracks: Vec<&'static Track>,
    cover: Element,
    children: Element,
) -> Element {
    let count = count_of(tracks.len(), "song", None);
    let length = length_of(&tracks);
    rsx! {
        header { class: "flex flex-col gap-4 @xl/page:flex-row @xl/page:items-end",
            {cover}
            div { class: "flex min-w-0 flex-col gap-1",
                p { class: "text-muted-foreground text-xs", "{kind}" }
                h1 { class: "text-2xl font-semibold text-balance break-words @3xl/page:text-3xl", "{title}" }
                p { class: "text-muted-foreground max-w-md text-[13px]", "{line}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{count}, {length}" }
                div { class: "flex flex-wrap items-center gap-2 pt-2", {children} }
            }
        }
    }
}

#[component]
fn AlbumGrid(store: Store, albums: Vec<&'static Album>) -> Element {
    rsx! {
        ul { class: "-mx-2 grid grid-cols-2 gap-1 @2xl/page:grid-cols-3 @4xl/page:grid-cols-4",
            for album in albums {
                li { key: "{album.id}",
                    button {
                        r#type: "button",
                        class: ALBUM_CARD,
                        onclick: move |_| act(store, |player| player.go(Page::Album(album.id))),
                        MeshTile { seed: album.title, class: "aspect-square h-auto w-full rounded-lg" }
                        span { class: "flex min-w-0 flex-col",
                            span { class: "truncate text-[13px] font-medium", "{album.title}" }
                            span { class: "text-muted-foreground truncate text-xs", "{album.artist}, {album.year}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AlbumPage(store: Store, id: &'static str) -> Element {
    let album = album_of(id);
    let tracks = album_tracks(id);
    let others: Vec<&'static Album> = ALBUMS.iter().filter(|other| other.id != id).collect();
    rsx! {
        div { class: PAGE,
            PageHead {
                kind: "Album, {album.year}",
                title: album.title,
                line: "{album.artist}. {album.blurb}",
                tracks: tracks.clone(),
                cover: rsx! {
                    MeshTile { seed: album.title, class: "size-40 rounded-xl" }
                },
                PlayAll { store, tracks: tracks.clone() }
            }
            TrackList { store, tracks }
            section { class: "flex flex-col gap-2",
                h2 { class: "text-sm font-medium", "More from your collection" }
                AlbumGrid { store, albums: others }
            }
        }
    }
}

#[component]
fn PlaylistPage(store: Store, id: u32) -> Element {
    let playlist = store.read().playlist(id).cloned();
    let tracks = store.read().playlist_tracks(id);
    let Some(playlist) = playlist else {
        return rsx! {
            EmptyNote {
                title: "This playlist is gone",
                line: "Pick another one in the sidebar.",
                icon: rsx! {
                    MusicIcon { class: "size-4" }
                },
            }
        };
    };
    let name = playlist.name.clone();
    let delete = move |_| {
        let deleted = playlist.clone();
        act(store, |player| player.delete_playlist(id));
        let restore = move |_: &MouseEvent| {
            act(store, |player| player.restore_playlist(deleted.clone()));
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message("Playlist deleted", options);
    };
    rsx! {
        div { class: PAGE,
            PageHead {
                kind: "Playlist",
                title: name.clone(),
                line: "Only you can see this playlist.",
                tracks: tracks.clone(),
                cover: rsx! {
                    MeshTile { seed: name.clone(), class: "size-40 rounded-xl" }
                },
                PlayAll { store, tracks: tracks.clone() }
                Button { variant: ButtonVariant::Outline, onclick: delete,
                    TrashIcon {}
                    "Delete playlist"
                }
            }
            if tracks.is_empty() {
                EmptyNote {
                    title: "No songs here yet",
                    line: "Open the menu of any song and choose Add to playlist.",
                    icon: rsx! {
                        MusicIcon { class: "size-4" }
                    },
                }
            } else {
                TrackList { store, tracks, playlist: id, shows_album: true }
            }
        }
    }
}

#[component]
fn LikedPage(store: Store) -> Element {
    let tracks = store.read().liked_tracks();
    rsx! {
        div { class: PAGE,
            PageHead {
                kind: "Playlist",
                title: "Liked songs",
                line: "Every song you gave a heart, newest first.",
                tracks: tracks.clone(),
                cover: rsx! {
                    span { class: "bg-primary/10 text-primary-ink grid size-40 place-items-center rounded-xl",
                        HeartIcon { class: "size-12", fill: "currentColor" }
                    }
                },
                PlayAll { store, tracks: tracks.clone() }
            }
            if tracks.is_empty() {
                EmptyNote {
                    title: "No liked songs yet",
                    line: "Press the heart beside a song to keep it here.",
                    icon: rsx! {
                        HeartIcon { class: "size-4" }
                    },
                }
            } else {
                TrackList { store, tracks, shows_album: true }
            }
        }
    }
}

#[component]
fn SearchPage(store: Store) -> Element {
    let player = store.read();
    let query = player.query.trim().to_string();
    let tracks = player.found_tracks();
    let albums = player.found_albums();
    let is_empty = tracks.is_empty() && albums.is_empty();
    if is_empty {
        return rsx! {
            div { class: "flex flex-col items-center",
                EmptyNote {
                    title: "Nothing matches your search",
                    line: "Try a song, an album or an artist, such as Windfall or Ivo Tarn.",
                    icon: rsx! {
                        SearchIcon { class: "size-4" }
                    },
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| act(store, |player| player.query = String::new()),
                    "Clear search"
                }
            }
        };
    }
    rsx! {
        div { class: PAGE,
            h1 { class: "text-lg font-semibold break-words", "Results for {query}" }
            if !albums.is_empty() {
                section { class: "flex flex-col gap-2",
                    h2 { class: "text-sm font-medium", {count_of(albums.len(), "album", None)} }
                    AlbumGrid { store, albums }
                }
            }
            if !tracks.is_empty() {
                section { class: "flex flex-col gap-2",
                    h2 { class: "text-sm font-medium", {count_of(tracks.len(), "song", None)} }
                    TrackList { store, tracks, shows_album: true }
                }
            }
        }
    }
}

#[component]
fn LibraryPage(store: Store) -> Element {
    let albums: Vec<&'static Album> = ALBUMS.iter().collect();
    rsx! {
        div { class: PAGE,
            h1 { class: "text-2xl font-semibold", "Albums" }
            AlbumGrid { store, albums }
        }
    }
}

fn body_of(store: Store, page: Page) -> Element {
    match page {
        Page::Library => rsx! {
            LibraryPage { store }
        },
        Page::Album(id) => rsx! {
            AlbumPage { store, id }
        },
        Page::Playlist(id) => rsx! {
            PlaylistPage { store, id }
        },
        Page::Liked => rsx! {
            LikedPage { store }
        },
    }
}

#[component]
pub fn PageView(store: Store) -> Element {
    let page = store.read().page;
    let is_searching = store.read().is_searching();
    rsx! {
        div { class: "@container/page min-h-0 flex-1 overflow-y-auto",
            if is_searching {
                SearchPage { store }
            } else {
                {body_of(store, page)}
            }
        }
    }
}
