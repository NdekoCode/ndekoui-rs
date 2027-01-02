use gpui::Role;
use ndekoui_gpui::icons::{
    DiscIcon, EllipsisIcon, ListIcon, PlayIcon, PlaylistIcon, PlusIcon, TrashIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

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

fn row_look() -> Look {
    Look::new()
        .group("row")
        .relative()
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .pr_1()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_within(|look| look.bg(theme().foreground.opacity(0.04)))
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .when_data("current", |look| look.bg(theme().primary.opacity(0.07)))
}

fn play_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1p5()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn title_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().foreground)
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

struct TrackMenu {
    key: Key,
    store: Store,
    track: &'static Track,
    playlist: Option<u32>,
}

component!(TrackMenu);

impl TrackMenu {
    #[track_caller]
    pub fn new(store: Store, track: &'static Track) -> Self {
        Self {
            key: Key::here(),
            store,
            track,
            playlist: None,
        }
    }

    pub fn playlist(mut self, playlist: u32) -> Self {
        self.playlist = Some(playlist);
        self
    }
}

impl RenderOnce for TrackMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            track,
            playlist,
            ..
        } = self;

        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let choices: Vec<(u32, String)> = store
            .read()
            .playlists
            .iter()
            .map(|playlist| (playlist.id, playlist.name.clone()))
            .collect();
        let play_next = {
            let store = store.clone();
            let track = track.clone();
            move |_| {
                act(store, |player| player.queue_next(track.id));
                toast::message(format!("{} plays next", track.title), ToastOptions::new());
            }
        };
        let play_last = {
            let store = store.clone();
            let track = track.clone();
            move |_| {
                act(store, |player| player.queue_last(track.id));
                toast::message(
                    format!("{} added to the queue", track.title),
                    ToastOptions::new(),
                );
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([
                        trigger,
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .rounded_full(),
                    ]))
                    .aria_label(format!("More for {}", track.title))
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .align(Align::End)
                    .child(
                        DropdownMenuItem::new()
                            .on_click(play_next)
                            .child(ListIcon::new())
                            .child("Play next"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click(play_last)
                            .child(PlaylistIcon::new())
                            .child("Add to queue"),
                    )
                    .when(!choices.is_empty(), |parent| {
                        parent.child(
                            DropdownMenuSub::new()
                                .child(
                                    DropdownMenuSubTrigger::new()
                                        .child(PlusIcon::new())
                                        .child("Add to playlist"),
                                )
                                .child(DropdownMenuSubContent::new().children(
                                    choices.clone().into_iter().map(|(id, name)| {
                                        DropdownMenuItem::new()
                                            .key(id.to_string())
                                            .on_click({
                                                let name = name.clone();
                                                {
                                                    let store = store.clone();
                                                    move |_| add_to(store, id, &name, track)
                                                }
                                            })
                                            .child(name)
                                    }),
                                )),
                        )
                    })
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let store = store.clone();
                                let track = track.clone();
                                move |_| act(store, |player| player.go(Page::Album(track.album)))
                            })
                            .child(DiscIcon::new())
                            .child("Go to album"),
                    )
                    .when_some(playlist, |parent, id| {
                        parent.child(
                            DropdownMenuItem::new()
                                .on_click(move |_| {
                                    act(store, |player| player.remove_from_playlist(id, track.id))
                                })
                                .child(TrashIcon::new())
                                .child("Remove from playlist"),
                        )
                    }),
            )
    }
}

struct TrackMark {
    key: Key,
    number: usize,
    is_current: bool,
    is_playing: bool,
}

component!(TrackMark);

impl TrackMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            number: 0,
            is_current: false,
            is_playing: false,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    pub fn is_playing(mut self, is_playing: bool) -> Self {
        self.is_playing = is_playing;
        self
    }
}

impl RenderOnce for TrackMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            number,
            is_current,
            is_playing,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_6()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular()
                    .children_look(|look| look.col_start(1).row_start(1)),
            )
            .map(|parent| {
                if is_current {
                    return parent.child(
                        LevelBars::new()
                            .look(Look::new().h_3().gap_0p5())
                            .is_active(is_playing)
                            .count(3),
                    );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .transition(Moves::OPACITY, 150, Curve::Default)
                                    .group_hover("row", |look| look.opacity(0.0))
                                    .group_focus_within("row", |look| look.opacity(0.0)),
                            )
                            .child(number.to_string()),
                    )
                    .child(
                        PlayIcon::new().look(
                            Look::new()
                                .text_color(theme().foreground)
                                .size_3p5()
                                .opacity(0.0)
                                .transition(Moves::OPACITY, 150, Curve::Default)
                                .group_hover("row", |look| look.opacity(1.0))
                                .group_focus_within("row", |look| look.opacity(1.0)),
                        ),
                    )
            })
    }
}

pub struct TrackList {
    key: Key,
    store: Store,
    tracks: Vec<&'static Track>,
    playlist: Option<u32>,
    shows_album: bool,
}

component!(TrackList);

#[allow(dead_code)]
impl TrackList {
    #[track_caller]
    pub fn new(store: Store, tracks: Vec<&'static Track>) -> Self {
        Self {
            key: Key::here(),
            store,
            tracks,
            playlist: None,
            shows_album: false,
        }
    }

    pub fn playlist(mut self, playlist: u32) -> Self {
        self.playlist = Some(playlist);
        self
    }

    pub fn shows_album(mut self, shows_album: bool) -> Self {
        self.shows_album = shows_album;
        self
    }
}

impl RenderOnce for TrackList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            tracks,
            playlist,
            shows_album,
            ..
        } = self;

        let player = store.read();
        let is_playing = player.is_playing;
        let ids: Vec<u32> = tracks.iter().map(|track| track.id).collect();
        let press = {
            let store = store.clone();
            move |ids: &[u32], index: usize| {
                let track = ids[index];
                act(store, |player| {
                    if player.is_current_track(track) {
                        player.toggle();
                        return;
                    }
                    player.play_from(ids, index);
                });
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_px())
            .role(Role::List)
            .children(tracks.iter().copied().enumerate().map(|(index, track)| {
                div()
                    .id(track.id.to_string())
                    .look(row_look())
                    .data("current", player.is_current_track(track.id))
                    .data("current=false", !player.is_current_track(track.id))
                    .data("current=true", player.is_current_track(track.id))
                    .child(
                        html::button()
                            .look(play_look())
                            .on_click({
                                let ids = ids.clone();
                                {
                                    let index = index.clone();
                                    let press = press.clone();
                                    move |_| press(&ids, index)
                                }
                            })
                            .child(
                                TrackMark::new()
                                    .number(index + 1)
                                    .is_current(player.is_current_track(track.id))
                                    .is_playing(is_playing),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                                title_tone_of(player.is_current_track(track.id)),
                                            ]))
                                            .child(track.title),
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
                                            .child(album_of(track.album).artist),
                                    ),
                            )
                            .when(shows_album, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .hidden()
                                                .w_40()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .at_container_named("page", px(768.0), |look| {
                                                    look.block()
                                                }),
                                        )
                                        .child(album_of(track.album).title),
                                )
                            }),
                    )
                    .child(LikeButton::new(store, track))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_10()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(clock_of(f64::from(track.seconds))),
                    )
                    .child(
                        TrackMenu::new(store, track)
                            .when_some(playlist, |parent, playlist| parent.playlist(playlist)),
                    )
            }))
    }
}
