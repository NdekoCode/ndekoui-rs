use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CaptionsIcon, PauseIcon, PlayIcon, PlaylistIcon, RepeatIcon, RepeatOneIcon, ShuffleIcon,
    SkipBackIcon, SkipForwardIcon, Volume2Icon, VolumeXIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;

use super::data::{Track, album_of};
use super::model::{Page, Panel, Repeat, clock_of};
use super::parts::{GlyphSwap, LikeButton};
use super::store::{Store, act};

const TOGGLE: &str =
    "text-muted-foreground aria-pressed:bg-primary/10 aria-pressed:text-primary-ink rounded-full";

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

#[component]
fn Tool(
    #[props(into)] label: String,
    is_on: bool,
    #[props(into)] class: Option<String>,
    on_press: EventHandler<()>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: cn(&[TOGGLE, &caller_classes]),
            aria_label: label,
            aria_pressed: "{is_on}",
            onclick: move |_| on_press.call(()),
            {children}
        }
    }
}

#[component]
fn Transport(store: Store) -> Element {
    let is_playing = store.read().is_playing;
    let is_shuffled = store.read().is_shuffled;
    let repeat = store.read().repeat;
    rsx! {
        div { role: "group", aria_label: "Playback", class: "flex items-center gap-1.5",
            Tool {
                label: "Shuffle",
                is_on: is_shuffled,
                class: "hidden @4xl:inline-flex",
                on_press: move |_| act(store, |player| player.toggle_shuffle()),
                ShuffleIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "hidden rounded-full @md:inline-flex",
                aria_label: "Previous song",
                onclick: move |_| act(store, |player| player.previous()),
                SkipBackIcon {}
            }
            Button {
                size: ButtonSize::IconLg,
                aria_label: play_label_of(is_playing),
                onclick: move |_| act(store, |player| player.toggle()),
                GlyphSwap {
                    is_on: is_playing,
                    on: rsx! {
                        PauseIcon {}
                    },
                    off: rsx! {
                        PlayIcon {}
                    },
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "rounded-full",
                aria_label: "Next song",
                onclick: move |_| act(store, |player| player.next()),
                SkipForwardIcon {}
            }
            Tool {
                label: repeat_label_of(repeat),
                is_on: repeat != Repeat::Off,
                class: "hidden @4xl:inline-flex",
                on_press: move |_| act(store, |player| player.cycle_repeat()),
                GlyphSwap {
                    is_on: repeat == Repeat::One,
                    on: rsx! {
                        RepeatOneIcon {}
                    },
                    off: rsx! {
                        RepeatIcon {}
                    },
                }
            }
        }
    }
}

#[component]
fn Progress(store: Store, track: &'static Track) -> Element {
    let elapsed = store.read().elapsed;
    let length = f64::from(track.seconds);
    let spoken = move |(_, value, _): (String, f64, usize)| {
        let at = clock_of(value);
        let end = clock_of(length);
        format!("{at} of {end}")
    };
    let seek = move |values: Vec<f64>| {
        let Some(seconds) = values.first().copied() else {
            return;
        };
        act(store, |player| player.seek(seconds));
    };
    rsx! {
        div { class: "flex w-full items-center gap-2.5",
            span { class: "text-muted-foreground w-9 text-end text-xs tabular-nums", {clock_of(elapsed)} }
            Slider {
                class: "min-w-0 flex-1",
                value: vec![elapsed],
                max: length,
                step: 1.0,
                thumb_labels: vec!["Position in the song".to_string()],
                get_aria_value_text: spoken,
                on_value_change: seek,
            }
            span { class: "text-muted-foreground w-9 text-xs tabular-nums", {clock_of(length)} }
        }
    }
}

#[component]
fn Volume(store: Store) -> Element {
    let volume = store.read().heard_volume();
    let is_silent = volume <= 0.0;
    let change = move |values: Vec<f64>| {
        let Some(volume) = values.first().copied() else {
            return;
        };
        act(store, |player| player.set_volume(volume));
    };
    rsx! {
        div { class: "hidden w-32 items-center gap-1.5 @5xl:flex",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground rounded-full",
                aria_label: mute_label_of(is_silent),
                onclick: move |_| act(store, |player| player.is_muted = !player.is_muted),
                GlyphSwap {
                    is_on: is_silent,
                    on: rsx! {
                        VolumeXIcon {}
                    },
                    off: rsx! {
                        Volume2Icon {}
                    },
                }
            }
            Slider {
                class: "min-w-0 flex-1",
                value: vec![volume],
                thumb_labels: vec!["Volume".to_string()],
                on_value_change: change,
            }
        }
    }
}

#[component]
pub fn NowPlaying(store: Store) -> Element {
    let playing = store.read().playing();
    let panel = store.read().panel;
    let Some(track) = playing else {
        return rsx! {
            footer { class: "text-muted-foreground flex h-16 shrink-0 items-center justify-center text-[13px]",
                "The queue is empty. Pick a song to start."
            }
        };
    };
    let album = album_of(track.album);
    rsx! {
        footer {
            aria_label: "Now playing",
            class: "grid shrink-0 grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 px-3 pt-2 pb-3 @4xl:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)_minmax(0,1fr)] @4xl:px-4 @4xl:py-2.5",
            div { class: "flex min-w-0 items-center gap-2.5",
                button {
                    r#type: "button",
                    aria_label: "Open {album.title}",
                    class: "focus-visible:ring-ring/25 shrink-0 cursor-pointer rounded-md outline-none focus-visible:ring-[3px]",
                    onclick: move |_| act(store, |player| player.go(Page::Album(album.id))),
                    MeshTile { seed: album.title, class: "block size-11 rounded-md" }
                }
                div { class: "min-w-0",
                    p { class: "truncate text-[13px] font-medium", "{track.title}" }
                    p { class: "text-muted-foreground truncate text-xs", "{album.artist}" }
                }
                LikeButton { store, track, class: "hidden @md:inline-flex" }
            }
            div { class: "contents @4xl:flex @4xl:flex-col @4xl:items-center @4xl:gap-0.5",
                Transport { store }
                div { class: "col-span-2 w-full @4xl:max-w-xl",
                    Progress { store, track }
                }
            }
            div { class: "col-span-2 flex items-center justify-end gap-1 @max-4xl:hidden @4xl:col-span-1",
                Tool {
                    label: "Lyrics",
                    is_on: panel == Some(Panel::Lyrics),
                    on_press: move |_| act(store, |player| player.toggle_panel(Panel::Lyrics)),
                    CaptionsIcon {}
                }
                Tool {
                    label: "Queue",
                    is_on: panel == Some(Panel::Queue),
                    on_press: move |_| act(store, |player| player.toggle_panel(Panel::Queue)),
                    PlaylistIcon {}
                }
                Volume { store }
            }
        }
    }
}
