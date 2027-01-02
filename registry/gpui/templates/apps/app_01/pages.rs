use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::icons::{HeartIcon, MusicIcon, PauseIcon, PlayIcon, SearchIcon, TrashIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{ALBUMS, Album, Track, album_of, album_tracks};
use super::model::{Page, length_of};
use super::parts::{EmptyNote, GlyphSwap};
use super::store::{Store, act};
use super::track_list::TrackList;

fn page_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_6()
        .p_4()
        .at_container_named("page", px(768.0), |look| look.p_6())
}

fn album_card_look() -> Look {
    Look::new()
        .group("album")
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .p_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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

struct PlayAll {
    key: Key,
    store: Store,
    tracks: Vec<&'static Track>,
}

component!(PlayAll);

impl PlayAll {
    #[track_caller]
    pub fn new(store: Store, tracks: Vec<&'static Track>) -> Self {
        Self {
            key: Key::here(),
            store,
            tracks,
        }
    }
}

impl RenderOnce for PlayAll {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, tracks, .. } = self;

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
        Button::new()
            .disabled(tracks.is_empty())
            .on_click(press)
            .child(
                GlyphSwap::new()
                    .is_on(is_sounding)
                    .on(PauseIcon::new().into_any_element())
                    .off(PlayIcon::new().into_any_element()),
            )
            .child(play_label_of(is_sounding))
    }
}

struct PageHead {
    key: Key,
    kind: String,
    title: String,
    line: String,
    tracks: Vec<&'static Track>,
    cover: AnyElement,
    children: Vec<AnyElement>,
}

component!(PageHead);

impl PageHead {
    #[track_caller]
    pub fn new(tracks: Vec<&'static Track>) -> Self {
        Self {
            key: Key::here(),
            kind: String::new(),
            title: String::new(),
            line: String::new(),
            tracks,
            cover: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn cover(mut self, cover: impl IntoElement) -> Self {
        self.cover = cover.into_any_element();
        self
    }
}

impl ParentElement for PageHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            kind,
            title,
            line,
            tracks,
            cover,
            children,
            ..
        } = self;

        let count = count_of(tracks.len(), "song", None);
        let length = length_of(&tracks);
        div()
            .look(Look::new().flex().flex_col().gap_4().at_container_named(
                "page",
                px(576.0),
                |look| look.flex_row().items_end(),
            ))
            .child(cover)
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(kind),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .at_container_named("page", px(768.0), |look| {
                                        look.text_3xl().line_height(rems(2.25))
                                    }),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(28.0))
                                    .text_size(px(13.0)),
                            )
                            .child(line),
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
                            .child(format!("{count}, {length}")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2().pt_2())
                            .children(children),
                    ),
            )
    }
}

struct AlbumGrid {
    key: Key,
    store: Store,
    albums: Vec<&'static Album>,
}

component!(AlbumGrid);

impl AlbumGrid {
    #[track_caller]
    pub fn new(store: Store, albums: Vec<&'static Album>) -> Self {
        Self {
            key: Key::here(),
            store,
            albums,
        }
    }
}

impl RenderOnce for AlbumGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, albums, .. } = self;

        div()
            .look(
                Look::new()
                    .mx_neg_2()
                    .grid()
                    .grid_cols(2)
                    .gap_1()
                    .at_container_named("page", px(672.0), |look| look.grid_cols(3))
                    .at_container_named("page", px(896.0), |look| look.grid_cols(4)),
            )
            .role(Role::List)
            .children(albums.into_iter().map(|album| {
                div().id(album.id).child(
                    html::button()
                        .look(album_card_look())
                        .on_click({
                            let album = album.clone();
                            let store = store.clone();
                            move |_| act(store, |player| player.go(Page::Album(album.id)))
                        })
                        .child(
                            MeshTile::new()
                                .look(
                                    Look::new()
                                        .aspect_square()
                                        .h_auto()
                                        .w_full()
                                        .rounded(theme().radius_lg),
                                )
                                .seed(album.title),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_col())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(album.title),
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
                                        .child(format!("{}, {}", album.artist, album.year)),
                                ),
                        ),
                )
            }))
    }
}

struct AlbumPage {
    key: Key,
    store: Store,
    id: &'static str,
}

component!(AlbumPage);

impl AlbumPage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: "",
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for AlbumPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, id, .. } = self;

        let album = album_of(id);
        let tracks = album_tracks(id);
        let others: Vec<&'static Album> = ALBUMS.iter().filter(|other| other.id != id).collect();
        div()
            .look(page_look())
            .child(
                PageHead::new(tracks.clone())
                    .kind(format!("Album, {}", album.year))
                    .title(album.title)
                    .line(format!("{}. {}", album.artist, album.blurb))
                    .cover(
                        MeshTile::new()
                            .look(Look::new().size_40().rounded(theme().radius_xl))
                            .seed(album.title)
                            .into_any_element(),
                    )
                    .child(PlayAll::new(store, tracks.clone())),
            )
            .child(TrackList::new(store, tracks))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("More from your collection"),
                    )
                    .child(AlbumGrid::new(store, others)),
            )
    }
}

struct PlaylistPage {
    key: Key,
    store: Store,
    id: u32,
}

component!(PlaylistPage);

impl PlaylistPage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for PlaylistPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, id, .. } = self;

        let playlist = store.read().playlist(id).cloned();
        let tracks = store.read().playlist_tracks(id);
        let Some(playlist) = playlist else {
            return EmptyNote::new()
                .title("This playlist is gone")
                .line("Pick another one in the sidebar.")
                .icon(
                    MusicIcon::new()
                        .look(Look::new().size_4())
                        .into_any_element(),
                )
                .into_any_element();
        };
        let name = playlist.name.clone();
        let delete = {
            let id = id.clone();
            let store = store.clone();
            move |_| {
                let deleted = playlist.clone();
                act(store, |player| player.delete_playlist(id));
                let restore = {
                    let store = store.clone();
                    move |_: &ClickEvent| {
                        act(store, |player| player.restore_playlist(deleted.clone()));
                    }
                };
                let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
                toast::message("Playlist deleted", options);
            }
        };
        div()
            .look(page_look())
            .child(
                PageHead::new(tracks.clone())
                    .kind("Playlist")
                    .title(name.clone())
                    .line("Only you can see this playlist.")
                    .cover(
                        MeshTile::new()
                            .look(Look::new().size_40().rounded(theme().radius_xl))
                            .seed(name.clone())
                            .into_any_element(),
                    )
                    .child(PlayAll::new(store, tracks.clone()))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(delete)
                            .child(TrashIcon::new())
                            .child("Delete playlist"),
                    ),
            )
            .map(|parent| {
                if tracks.is_empty() {
                    return parent.child(
                        EmptyNote::new()
                            .title("No songs here yet")
                            .line("Open the menu of any song and choose Add to playlist.")
                            .icon(
                                MusicIcon::new()
                                    .look(Look::new().size_4())
                                    .into_any_element(),
                            ),
                    );
                }
                parent.child(TrackList::new(store, tracks).playlist(id).shows_album(true))
            })
            .into_any_element()
    }
}

struct LikedPage {
    key: Key,
    store: Store,
}

component!(LikedPage);

impl LikedPage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for LikedPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let tracks = store.read().liked_tracks();
        div()
            .look(page_look())
            .child(
                PageHead::new(tracks.clone())
                    .kind("Playlist")
                    .title("Liked songs")
                    .line("Every song you gave a heart, newest first.")
                    .cover(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.1))
                                    .text_color(theme().primary_ink)
                                    .size_40()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_xl),
                            )
                            .child(HeartIcon::new().look(Look::new().size_12()).filled())
                            .into_any_element(),
                    )
                    .child(PlayAll::new(store, tracks.clone())),
            )
            .map(|parent| {
                if tracks.is_empty() {
                    return parent.child(
                        EmptyNote::new()
                            .title("No liked songs yet")
                            .line("Press the heart beside a song to keep it here.")
                            .icon(
                                HeartIcon::new()
                                    .look(Look::new().size_4())
                                    .into_any_element(),
                            ),
                    );
                }
                parent.child(TrackList::new(store, tracks).shows_album(true))
            })
    }
}

struct SearchPage {
    key: Key,
    store: Store,
}

component!(SearchPage);

impl SearchPage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for SearchPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let player = store.read();
        let query = player.query.trim().to_string();
        let tracks = player.found_tracks();
        let albums = player.found_albums();
        let is_empty = tracks.is_empty() && albums.is_empty();
        if is_empty {
            return div()
                .look(Look::new().flex().flex_col().items_center())
                .child(
                    EmptyNote::new()
                        .title("Nothing matches your search")
                        .line("Try a song, an album or an artist, such as Windfall or Ivo Tarn.")
                        .icon(
                            SearchIcon::new()
                                .look(Look::new().size_4())
                                .into_any_element(),
                        ),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| act(store, |player| player.query = String::new()))
                        .child("Clear search"),
                )
                .into_any_element();
        }
        div()
            .look(page_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(format!("Results for {query}")),
            )
            .when(!albums.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(count_of(albums.len(), "album", None)),
                        )
                        .child(AlbumGrid::new(store, albums)),
                )
            })
            .when(!tracks.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(count_of(tracks.len(), "song", None)),
                        )
                        .child(TrackList::new(store, tracks).shows_album(true)),
                )
            })
            .into_any_element()
    }
}

struct LibraryPage {
    key: Key,
    store: Store,
}

component!(LibraryPage);

impl LibraryPage {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for LibraryPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let albums: Vec<&'static Album> = ALBUMS.iter().collect();
        div()
            .look(page_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Albums"),
            )
            .child(AlbumGrid::new(store, albums))
    }
}

fn body_of(store: Store, page: Page) -> AnyElement {
    match page {
        Page::Library => LibraryPage::new(store).into_any_element(),
        Page::Album(id) => AlbumPage::new(store).id(id).into_any_element(),
        Page::Playlist(id) => PlaylistPage::new(store).id(id).into_any_element(),
        Page::Liked => LikedPage::new(store).into_any_element(),
    }
}

pub struct PageView {
    key: Key,
    store: Store,
}

component!(PageView);

#[allow(dead_code)]
impl PageView {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for PageView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let page = store.read().page;
        let is_searching = store.read().is_searching();
        div()
            .look(
                Look::new()
                    .container_named("page")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll(),
            )
            .map(|parent| {
                if is_searching {
                    return parent.child(SearchPage::new(store));
                }
                parent.child(body_of(store, page))
            })
    }
}
