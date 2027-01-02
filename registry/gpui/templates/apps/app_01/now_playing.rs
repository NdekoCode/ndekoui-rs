use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CaptionsIcon, PauseIcon, PlayIcon, PlaylistIcon, RepeatIcon, RepeatOneIcon, ShuffleIcon,
    SkipBackIcon, SkipForwardIcon, Volume2Icon, VolumeXIcon,
};
use ndekoui_gpui::look::Track as Column;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;

use super::data::{Track, album_of};
use super::model::{Page, Panel, Repeat, clock_of};
use super::parts::{GlyphSwap, LikeButton};
use super::store::{Store, act};

/// Under this width, the transport and the progress each take their own place in the bar.
const BAR_BELOW_REM: f64 = 56.0;

fn toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .rounded_full()
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

fn repeat_label_of(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Off => "Repeat is off",
        Repeat::All => "Repeating the queue",
        Repeat::One => "Repeating this song",
    }
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause";
    }
    "Play"
}

fn mute_label_of(is_silent: bool) -> &'static str {
    if is_silent {
        return "Turn the sound on";
    }
    "Mute"
}

struct Tool {
    key: Key,
    label: String,
    is_on: bool,
    look: Option<Look>,
    on_press: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(Tool);

impl Tool {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            is_on: false,
            look: None,
            on_press: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(()) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl ParentElement for Tool {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tool {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            is_on,
            look,
            on_press,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        Button::new()
            .look(cn([toggle_look(), caller_looks]))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(label)
            .aria_pressed(is_on)
            .on_click(move |_| on_press.call(()))
            .children(children)
    }
}

struct Transport {
    key: Key,
    store: Store,
}

component!(Transport);

impl Transport {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Transport {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_playing = store.read().is_playing;
        let is_shuffled = store.read().is_shuffled;
        let repeat = store.read().repeat;
        div()
            .look(Look::new().flex().items_center().gap_1p5())
            .role(Role::Group)
            .aria_label("Playback")
            .child(
                Tool::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(896.0), |look| look.flex()),
                    )
                    .label("Shuffle")
                    .is_on(is_shuffled)
                    .on_press({
                        let store = store.clone();
                        move |_| act(store, |player| player.toggle_shuffle())
                    })
                    .child(ShuffleIcon::new()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .hidden()
                            .rounded_full()
                            .at_container(px(448.0), |look| look.flex()),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Previous song")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |player| player.previous())
                    })
                    .child(SkipBackIcon::new()),
            )
            .child(
                Button::new()
                    .size(ButtonSize::IconLg)
                    .aria_label(play_label_of(is_playing))
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |player| player.toggle())
                    })
                    .child(
                        GlyphSwap::new()
                            .is_on(is_playing)
                            .on(PauseIcon::new().into_any_element())
                            .off(PlayIcon::new().into_any_element()),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().rounded_full())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Next song")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |player| player.next())
                    })
                    .child(SkipForwardIcon::new()),
            )
            .child(
                Tool::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(896.0), |look| look.flex()),
                    )
                    .label(repeat_label_of(repeat))
                    .is_on(repeat != Repeat::Off)
                    .on_press(move |_| act(store, |player| player.cycle_repeat()))
                    .child(
                        GlyphSwap::new()
                            .is_on(repeat == Repeat::One)
                            .on(RepeatOneIcon::new().into_any_element())
                            .off(RepeatIcon::new().into_any_element()),
                    ),
            )
    }
}

struct Progress {
    key: Key,
    store: Store,
    track: &'static Track,
}

component!(Progress);

impl Progress {
    #[track_caller]
    pub fn new(store: Store, track: &'static Track) -> Self {
        Self {
            key: Key::here(),
            store,
            track,
        }
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, track, .. } = self;

        let elapsed = store.read().elapsed;
        let length = f64::from(track.seconds);
        let spoken = {
            let length = length.clone();
            move |(_, value, _): (String, f64, usize)| {
                let at = clock_of(value);
                let end = clock_of(length);
                format!("{at} of {end}")
            }
        };
        let seek = move |values: Vec<f64>| {
            let Some(seconds) = values.first().copied() else {
                return;
            };
            act(store, |player| player.seek(seconds));
        };
        div()
            .look(Look::new().flex().w_full().items_center().gap_2p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(clock_of(elapsed)),
            )
            .child(
                Slider::new()
                    .look(Look::new().min_w_0().flex_1())
                    .value(vec![elapsed])
                    .max(length)
                    .step(1.0)
                    .thumb_labels(vec!["Position in the song".to_string()])
                    .get_aria_value_text(Callback::new(spoken))
                    .on_value_change(seek),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(clock_of(length)),
            )
    }
}

struct Volume {
    key: Key,
    store: Store,
}

component!(Volume);

impl Volume {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Volume {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let volume = store.read().heard_volume();
        let is_silent = volume <= 0.0;
        let change = {
            let store = store.clone();
            move |values: Vec<f64>| {
                let Some(volume) = values.first().copied() else {
                    return;
                };
                act(store, |player| player.set_volume(volume));
            }
        };
        div()
            .look(
                Look::new()
                    .hidden()
                    .w_32()
                    .items_center()
                    .gap_1p5()
                    .at_container(px(1024.0), |look| look.flex()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .rounded_full(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(mute_label_of(is_silent))
                    .on_click(move |_| act(store, |player| player.is_muted = !player.is_muted))
                    .child(
                        GlyphSwap::new()
                            .is_on(is_silent)
                            .on(VolumeXIcon::new().into_any_element())
                            .off(Volume2Icon::new().into_any_element()),
                    ),
            )
            .child(
                Slider::new()
                    .look(Look::new().min_w_0().flex_1())
                    .value(vec![volume])
                    .thumb_labels(vec!["Volume".to_string()])
                    .on_value_change(change),
            )
    }
}

pub struct NowPlaying {
    key: Key,
    store: Store,
}

component!(NowPlaying);

#[allow(dead_code)]
impl NowPlaying {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for NowPlaying {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let bar = use_is_narrow(window, cx, BAR_BELOW_REM);
        let is_narrow = bar.is_narrow();
        let playing = store.read().playing();
        let panel = store.read().panel;
        let Some(track) = playing else {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_16()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.0)),
                )
                .child("The queue is empty. Pick a song to start.")
                .into_any_element();
        };
        let album = album_of(track.album);
        div()
            .look(
                Look::new()
                    .grid()
                    .flex_shrink_0()
                    .grid_columns(&[Column::Fr(1.0), Column::Auto])
                    .items_center()
                    .gap_x_3()
                    .gap_y_1()
                    .px_3()
                    .pt_2()
                    .pb_3()
                    .at_container(px(896.0), |look| {
                        look.grid_columns(&[Column::Fr(1.0), Column::Fr(1.4), Column::Fr(1.0)])
                            .px_4()
                            .py_2p5()
                    }),
            )
            .aria_label("Now playing")
            .child(bar.probe())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .rounded(theme().radius_md)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .aria_label(format!("Open {}", album.title))
                            .on_click({
                                let album = album.clone();
                                let store = store.clone();
                                move |_| act(store, |player| player.go(Page::Album(album.id)))
                            })
                            .child(
                                MeshTile::new()
                                    .look(Look::new().block().size_11().rounded(theme().radius_md))
                                    .seed(album.title),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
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
                                    .child(album.artist),
                            ),
                    )
                    .child(
                        LikeButton::new(store, track).look(
                            Look::new()
                                .hidden()
                                .at_container(px(448.0), |look| look.flex()),
                        ),
                    ),
            )
            .map(|parent| {
                let transport = Transport::new(store);
                let progress = div()
                    .look(
                        Look::new()
                            .col_span(2)
                            .w_full()
                            .at_container(px(896.0), |look| look.max_w(rems(36.0))),
                    )
                    .child(Progress::new(store, track));
                if is_narrow {
                    return parent.child(transport).child(progress);
                }
                let middle = div()
                    .look(Look::new().flex().flex_col().items_center().gap_0p5())
                    .child(transport)
                    .child(progress);
                parent.child(middle)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span(2)
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_1()
                            .below_container(px(896.0), |look| look.hidden())
                            .at_container(px(896.0), |look| look.col_span(1)),
                    )
                    .child(
                        Tool::new()
                            .label("Lyrics")
                            .is_on(panel == Some(Panel::Lyrics))
                            .on_press({
                                let store = store.clone();
                                move |_| act(store, |player| player.toggle_panel(Panel::Lyrics))
                            })
                            .child(CaptionsIcon::new()),
                    )
                    .child(
                        Tool::new()
                            .label("Queue")
                            .is_on(panel == Some(Panel::Queue))
                            .on_press({
                                let store = store.clone();
                                move |_| act(store, |player| player.toggle_panel(Panel::Queue))
                            })
                            .child(PlaylistIcon::new()),
                    )
                    .child(Volume::new(store)),
            )
            .into_any_element()
    }
}
