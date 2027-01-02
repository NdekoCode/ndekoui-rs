use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{DiscIcon, HeartIcon, MusicIcon, PlusIcon, Volume2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;

use super::dom::{focus_later, hold_typing};
use super::model::Page;
use super::store::{Store, act};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .size_8()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

const LIBRARY_OPENER: &str = "[data-sheet-open=\"library\"]";

const NAMING_OPENER: &str = "[aria-label=\"New playlist\"]:not([inert] *)";

fn row_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

struct NavRow {
    key: Key,
    store: Store,
    page: Page,
    label: String,
    meta: String,
    is_sounding: bool,
    children: Vec<AnyElement>,
}

component!(NavRow);

impl NavRow {
    #[track_caller]
    pub fn new(store: Store, page: Page) -> Self {
        Self {
            key: Key::here(),
            store,
            page,
            label: String::new(),
            meta: String::new(),
            is_sounding: false,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = meta.into();
        self
    }

    pub fn is_sounding(mut self, is_sounding: bool) -> Self {
        self.is_sounding = is_sounding;
        self
    }
}

impl ParentElement for NavRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for NavRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            page,
            label,
            meta,
            is_sounding,
            children,
            ..
        } = self;

        let is_searching = store.read().is_searching();
        let is_current = store.read().page == page && !is_searching;
        let press = move |_| {
            act(store, |player| player.go(page));
            focus_later(LIBRARY_OPENER);
        };
        div().child(
            html::button()
                .look(cn([row_look(), row_tone_of(is_current)]))
                .when_some(current_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(press)
                .children(children)
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(div().look(Look::new().truncate()).child(label))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child(meta),
                        ),
                )
                .when(is_sounding, |parent| {
                    parent.child(
                        Volume2Icon::new().look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    )
                }),
        )
    }
}

struct NewPlaylist {
    key: Key,
    store: Store,
    is_open: Signal<bool>,
}

component!(NewPlaylist);

impl NewPlaylist {
    #[track_caller]
    pub fn new(store: Store, is_open: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            store,
            is_open,
        }
    }
}

impl RenderOnce for NewPlaylist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, is_open, .. } = self;

        let name = use_signal(window, cx, String::new);
        let problem = use_signal(window, cx, || None::<&'static str>);
        let close = move || {
            is_open.set(false);
            name.set(String::new());
            problem.set(None);
            focus_later(NAMING_OPENER);
        };
        let submit = {
            let close = close.clone();
            move |_: FormEvent| {
                prevent_default();
                let found = store.peek().name_problem(&name.peek());
                if found.is_some() {
                    problem.set(found);
                    return;
                }
                act(store, |player| player.create_playlist(&name.peek()));
                close();
                focus_later(LIBRARY_OPENER);
            }
        };
        let press = {
            let close = close.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    stop_propagation();
                    close();
                }
            }
        };
        control::form(
            submit,
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.04))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded(theme().radius_lg)
                        .p_2()
                        .transition(Moves::OPACITY, 200, Curve::Default)
                        .starting(|look| look.opacity(0.0)),
                )
                .child(
                    Input::new()
                        .data("new-playlist", true)
                        .aria_label("Playlist name")
                        .aria_invalid(problem().is_some())
                        .placeholder("Playlist name")
                        .value(name())
                        .on_value_change(move |text: String| {
                            name.set(text);
                            problem.set(None);
                        })
                        .on_key_down(press),
                )
                .when_some(problem(), |parent, text| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Alert)
                            .child(text),
                    )
                })
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_1p5())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| close())
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .child("Create playlist"),
                        ),
                ),
        )
    }
}

pub struct NavRail {
    key: Key,
    store: Store,
}

component!(NavRail);

#[allow(dead_code)]
impl NavRail {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for NavRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_naming = use_signal(window, cx, || false);
        let player = store.read();
        let playing = player.playing().map(|track| track.id);
        let is_playing = player.is_playing;
        let liked = count_of(player.liked.len(), "song", None);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_2(),
                    )
                    .child(
                        DiscIcon::new().look(Look::new().text_color(theme().primary_ink).size_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Hushwave"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .child(
                        NavRow::new(store, Page::Library)
                            .label("Albums")
                            .meta("Your collection")
                            .child(
                                div()
                                    .look(tile_look())
                                    .child(MusicIcon::new().look(Look::new().size_4())),
                            ),
                    )
                    .child(
                        NavRow::new(store, Page::Liked)
                            .label("Liked songs")
                            .meta(liked)
                            .child(
                                div()
                                    .look(tile_look())
                                    .child(HeartIcon::new().look(Look::new().size_4())),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_1())
                    .role(Role::Navigation)
                    .aria_label("Playlists")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_between()
                                    .pl_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Playlists"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("New playlist")
                                    .aria_expanded(is_naming())
                                    .on_click(move |_| {
                                        is_naming.set(true);
                                        focus_later("[data-new-playlist]");
                                    })
                                    .child(PlusIcon::new()),
                            ),
                    )
                    .when(is_naming(), |parent| {
                        parent.child(NewPlaylist::new(store, is_naming))
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_neg_1()
                                    .flex()
                                    .min_h_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_px()
                                    .overflow_y_scroll()
                                    .px_1()
                                    .pb_1(),
                            )
                            .role(Role::List)
                            .children(player.playlists.iter().map(|playlist| {
                                NavRow::new(store, Page::Playlist(playlist.id))
                                    .key(playlist.id.to_string())
                                    .label(playlist.name.clone())
                                    .meta(count_of(playlist.tracks.len(), "song", None))
                                    .is_sounding(
                                        is_playing
                                            && playing
                                                .is_some_and(|id| playlist.tracks.contains(&id)),
                                    )
                                    .child(
                                        MeshTile::new()
                                            .look(Look::new().size_8().rounded(theme().radius_md))
                                            .seed(playlist.name.clone()),
                                    )
                            })),
                    )
                    .when(player.playlists.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("No playlists yet. Create the first one."),
                        )
                    }),
            )
    }
}
