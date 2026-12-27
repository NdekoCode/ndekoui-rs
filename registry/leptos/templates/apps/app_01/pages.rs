use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{HeartIcon, MusicIcon, PauseIcon, PlayIcon, SearchIcon, TrashIcon};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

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
    let playing = store.with(|player| player.playing());
    let Some(playing) = playing else {
        return false;
    };
    tracks.iter().any(|track| track.id == playing.id)
}

#[component]
fn PlayAll(store: Store, #[prop(into)] tracks: Signal<Vec<&'static Track>>) -> impl IntoView {
    let is_here = Memo::new(move |_| tracks.with(|tracks| holds_current(store, tracks)));
    let is_sounding = Memo::new(move |_| is_here.get() && store.with(|player| player.is_playing));
    let is_empty = Signal::derive(move || tracks.with(Vec::is_empty));
    let press = move |_: ev::MouseEvent| {
        let is_here = is_here.get_untracked();
        let ids: Vec<u32> =
            tracks.with_untracked(|tracks| tracks.iter().map(|track| track.id).collect());
        act(store, |player| {
            if is_here {
                player.toggle();
                return;
            }
            player.play_from(&ids, 0);
        });
    };
    view! {
        <Button disabled=is_empty on_click=press>
            <GlyphSwap
                is_on=is_sounding
                on=|| view! { <PauseIcon /> }
                off=|| view! { <PlayIcon /> }
            />
            {move || play_label_of(is_sounding.get())}
        </Button>
    }
}

#[component]
fn PageHead(
    #[prop(into)] kind: String,
    #[prop(into)] title: String,
    #[prop(into)] line: String,
    #[prop(into)] tracks: Signal<Vec<&'static Track>>,
    #[prop(into)] cover: ViewFn,
    children: Children,
) -> impl IntoView {
    let figures = move || {
        tracks.with(|tracks| {
            let count = count_of(tracks.len(), "song", None);
            let length = length_of(tracks);
            format!("{count}, {length}")
        })
    };
    view! {
        <header class="flex flex-col gap-4 @xl/page:flex-row @xl/page:items-end">
            {cover.run()}
            <div class="flex min-w-0 flex-col gap-1">
                <p class="text-muted-foreground text-xs">{kind}</p>
                <h1 class="text-2xl font-semibold text-balance break-words @3xl/page:text-3xl">
                    {title}
                </h1>
                <p class="text-muted-foreground max-w-md text-[13px]">{line}</p>
                <p class="text-muted-foreground text-xs tabular-nums">{figures}</p>
                <div class="flex flex-wrap items-center gap-2 pt-2">{children()}</div>
            </div>
        </header>
    }
}

fn album_card(store: Store, album: &'static Album) -> impl IntoView {
    view! {
        <li>
            <button
                type="button"
                class=ALBUM_CARD
                on:click=move |_| act(store, |player| player.go(Page::Album(album.id)))
            >
                <MeshTile seed=album.title class="aspect-square h-auto w-full rounded-lg" />
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-[13px] font-medium">{album.title}</span>
                    <span class="text-muted-foreground truncate text-xs">
                        {format!("{}, {}", album.artist, album.year)}
                    </span>
                </span>
            </button>
        </li>
    }
}

#[component]
fn AlbumGrid(store: Store, #[prop(into)] albums: Signal<Vec<&'static Album>>) -> impl IntoView {
    view! {
        <ul class="-mx-2 grid grid-cols-2 gap-1 @2xl/page:grid-cols-3 @4xl/page:grid-cols-4">
            <For
                each=move || albums.get()
                key=|album| album.id
                children=move |album| album_card(store, album)
            />
        </ul>
    }
}

#[component]
fn AlbumPage(store: Store, id: &'static str) -> impl IntoView {
    let album = album_of(id);
    let tracks = Signal::stored(album_tracks(id));
    let others: Vec<&'static Album> = ALBUMS.iter().filter(|other| other.id != id).collect();
    let others = Signal::stored(others);
    view! {
        <div class=PAGE>
            <PageHead
                kind=format!("Album, {}", album.year)
                title=album.title
                line=format!("{}. {}", album.artist, album.blurb)
                tracks=tracks
                cover=move || view! { <MeshTile seed=album.title class="size-40 rounded-xl" /> }
            >
                <PlayAll store=store tracks=tracks />
            </PageHead>
            <TrackList store=store tracks=tracks />
            <section class="flex flex-col gap-2">
                <h2 class="text-sm font-medium">"More from your collection"</h2>
                <AlbumGrid store=store albums=others />
            </section>
        </div>
    }
}

fn gone_playlist() -> AnyView {
    view! {
        <EmptyNote
            title="This playlist is gone"
            line="Pick another one in the sidebar."
            icon=|| view! { <MusicIcon class="size-4" /> }
        />
    }
    .into_any()
}

#[component]
fn PlaylistPage(store: Store, id: u32) -> impl IntoView {
    let found = store.with_untracked(|player| player.playlist(id).cloned());
    let Some(playlist) = found else {
        return gone_playlist();
    };
    let tracks = Memo::new(move |_| store.with(|player| player.playlist_tracks(id)));
    let name = StoredValue::new(playlist.name);
    let delete = move |_: ev::MouseEvent| {
        let found = store.with_untracked(|player| player.playlist(id).cloned());
        let Some(deleted) = found else {
            return;
        };
        act(store, |player| player.delete_playlist(id));
        let restore = move |_: &ev::MouseEvent| {
            act(store, |player| player.restore_playlist(deleted.clone()));
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message("Playlist deleted", options);
    };
    let empty = || {
        view! {
            <EmptyNote
                title="No songs here yet"
                line="Open the menu of any song and choose Add to playlist."
                icon=|| view! { <MusicIcon class="size-4" /> }
            />
        }
    };
    view! {
        <div class=PAGE>
            <PageHead
                kind="Playlist"
                title=name.get_value()
                line="Only you can see this playlist."
                tracks=tracks
                cover=move || {
                    view! { <MeshTile seed=name.get_value() class="size-40 rounded-xl" /> }
                }
            >
                <PlayAll store=store tracks=tracks />
                <Button variant=ButtonVariant::Outline on_click=delete>
                    <TrashIcon />
                    "Delete playlist"
                </Button>
            </PageHead>
            <Show when=move || tracks.with(|tracks| !tracks.is_empty()) fallback=empty>
                <TrackList store=store tracks=tracks playlist=Some(id) shows_album=true />
            </Show>
        </div>
    }
    .into_any()
}

#[component]
fn LikedPage(store: Store) -> impl IntoView {
    let tracks = Memo::new(move |_| store.with(|player| player.liked_tracks()));
    let cover = || {
        view! {
            <span class="bg-primary/10 text-primary-ink grid size-40 place-items-center rounded-xl">
                <HeartIcon class="size-12" fill="currentColor" />
            </span>
        }
    };
    let empty = || {
        view! {
            <EmptyNote
                title="No liked songs yet"
                line="Press the heart beside a song to keep it here."
                icon=|| view! { <HeartIcon class="size-4" /> }
            />
        }
    };
    view! {
        <div class=PAGE>
            <PageHead
                kind="Playlist"
                title="Liked songs"
                line="Every song you gave a heart, newest first."
                tracks=tracks
                cover=cover
            >
                <PlayAll store=store tracks=tracks />
            </PageHead>
            <Show when=move || tracks.with(|tracks| !tracks.is_empty()) fallback=empty>
                <TrackList store=store tracks=tracks shows_album=true />
            </Show>
        </div>
    }
}

#[component]
fn NoResults(store: Store) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center">
            <EmptyNote
                title="Nothing matches your search"
                line="Try a song, an album or an artist, such as Windfall or Ivo Tarn."
                icon=|| view! { <SearchIcon class="size-4" /> }
            />
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_: ev::MouseEvent| {
                    act(store, |player| player.query = String::new());
                }
            >
                "Clear search"
            </Button>
        </div>
    }
}

#[component]
fn SearchPage(store: Store) -> impl IntoView {
    let query = move || store.with(|player| player.query.trim().to_string());
    let tracks = Memo::new(move |_| store.with(|player| player.found_tracks()));
    let albums = Memo::new(move |_| store.with(|player| player.found_albums()));
    let has_tracks = move || tracks.with(|tracks| !tracks.is_empty());
    let has_albums = move || albums.with(|albums| !albums.is_empty());
    let has_results = move || has_tracks() || has_albums();
    let track_count = move || count_of(tracks.with(Vec::len), "song", None);
    let album_count = move || count_of(albums.with(Vec::len), "album", None);
    view! {
        <Show when=has_results fallback=move || view! { <NoResults store=store /> }>
            <div class=PAGE>
                <h1 class="text-lg font-semibold break-words">"Results for " {query}</h1>
                <Show when=has_albums>
                    <section class="flex flex-col gap-2">
                        <h2 class="text-sm font-medium">{album_count}</h2>
                        <AlbumGrid store=store albums=albums />
                    </section>
                </Show>
                <Show when=has_tracks>
                    <section class="flex flex-col gap-2">
                        <h2 class="text-sm font-medium">{track_count}</h2>
                        <TrackList store=store tracks=tracks shows_album=true />
                    </section>
                </Show>
            </div>
        </Show>
    }
}

#[component]
fn LibraryPage(store: Store) -> impl IntoView {
    let albums: Vec<&'static Album> = ALBUMS.iter().collect();
    view! {
        <div class=PAGE>
            <h1 class="text-2xl font-semibold">"Albums"</h1>
            <AlbumGrid store=store albums=Signal::stored(albums) />
        </div>
    }
}

fn body_of(store: Store, page: Page) -> AnyView {
    match page {
        Page::Library => view! { <LibraryPage store=store /> }.into_any(),
        Page::Album(id) => view! { <AlbumPage store=store id=id /> }.into_any(),
        Page::Playlist(id) => view! { <PlaylistPage store=store id=id /> }.into_any(),
        Page::Liked => view! { <LikedPage store=store /> }.into_any(),
    }
}

#[component]
pub fn PageView(store: Store) -> impl IntoView {
    let page = Memo::new(move |_| store.with(|player| player.page));
    let is_searching = Memo::new(move |_| store.with(|player| player.is_searching()));
    view! {
        <div class="@container/page min-h-0 flex-1 overflow-y-auto">
            <Show
                when=move || is_searching.get()
                fallback=move || move || body_of(store, page.get())
            >
                <SearchPage store=store />
            </Show>
        </div>
    }
}
