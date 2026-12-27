use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CaptionsIcon, PauseIcon, PlayIcon, PlaylistIcon, RepeatIcon, RepeatOneIcon, ShuffleIcon,
    SkipBackIcon, SkipForwardIcon, Volume2Icon, VolumeXIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;

use super::data::{TRACKS, Track, album_of};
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
    #[prop(into)] label: Signal<String>,
    #[prop(into)] is_on: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[TOGGLE, &caller_classes])
    });
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=classes
            attr:aria-label=move || label.get()
            attr:aria-pressed=move || is_on.get().to_string()
            on_click=move |_: ev::MouseEvent| on_press.run(())
        >
            {children()}
        </Button>
    }
}

#[component]
fn Transport(store: Store) -> impl IntoView {
    let is_playing = Memo::new(move |_| store.with(|player| player.is_playing));
    let is_shuffled = Memo::new(move |_| store.with(|player| player.is_shuffled));
    let repeat = Memo::new(move |_| store.with(|player| player.repeat));
    let repeat_label = Signal::derive(move || repeat_label_of(repeat.get()).to_string());
    let is_repeating = Signal::derive(move || repeat.get() != Repeat::Off);
    let is_repeating_one = Signal::derive(move || repeat.get() == Repeat::One);
    view! {
        <div role="group" aria-label="Playback" class="flex items-center gap-1.5">
            <Tool
                label="Shuffle"
                is_on=is_shuffled
                class="hidden @4xl:inline-flex"
                on_press=move |()| act(store, |player| player.toggle_shuffle())
            >
                <ShuffleIcon />
            </Tool>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="hidden rounded-full @md:inline-flex"
                attr:aria-label="Previous song"
                on_click=move |_: ev::MouseEvent| act(store, |player| player.previous())
            >
                <SkipBackIcon />
            </Button>
            <Button
                size=ButtonSize::IconLg
                attr:aria-label=move || play_label_of(is_playing.get())
                on_click=move |_: ev::MouseEvent| act(store, |player| player.toggle())
            >
                <GlyphSwap
                    is_on=is_playing
                    on=|| view! { <PauseIcon /> }
                    off=|| view! { <PlayIcon /> }
                />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="rounded-full"
                attr:aria-label="Next song"
                on_click=move |_: ev::MouseEvent| act(store, |player| player.next())
            >
                <SkipForwardIcon />
            </Button>
            <Tool
                label=repeat_label
                is_on=is_repeating
                class="hidden @4xl:inline-flex"
                on_press=move |()| act(store, |player| player.cycle_repeat())
            >
                <GlyphSwap
                    is_on=is_repeating_one
                    on=|| view! { <RepeatOneIcon /> }
                    off=|| view! { <RepeatIcon /> }
                />
            </Tool>
        </div>
    }
}

#[component]
fn Progress(store: Store, #[prop(into)] track: Signal<&'static Track>) -> impl IntoView {
    let elapsed = Memo::new(move |_| store.with(|player| player.elapsed));
    let length = Signal::derive(move || f64::from(track.get().seconds));
    let value = Signal::derive(move || vec![elapsed.get()]);
    let spoken = Callback::new(move |(_, value, _): (String, f64, usize)| {
        let at = clock_of(value);
        let end = clock_of(length.get());
        format!("{at} of {end}")
    });
    let seek = move |values: Vec<f64>| {
        let Some(seconds) = values.first().copied() else {
            return;
        };
        act(store, |player| player.seek(seconds));
    };
    view! {
        <div class="flex w-full items-center gap-2.5">
            <span class="text-muted-foreground w-9 text-end text-xs tabular-nums">
                {move || clock_of(elapsed.get())}
            </span>
            <Slider
                class="min-w-0 flex-1"
                value=value
                max=length
                step=1.0
                thumb_labels=vec!["Position in the song".to_string()]
                get_aria_value_text=spoken
                on_value_change=seek
            />
            <span class="text-muted-foreground w-9 text-xs tabular-nums">{move || clock_of(length.get())}</span>
        </div>
    }
}

#[component]
fn Volume(store: Store) -> impl IntoView {
    let volume = Memo::new(move |_| store.with(|player| player.heard_volume()));
    let value = Signal::derive(move || vec![volume.get()]);
    let is_silent = Signal::derive(move || volume.get() <= 0.0);
    let change = move |values: Vec<f64>| {
        let Some(volume) = values.first().copied() else {
            return;
        };
        act(store, |player| player.set_volume(volume));
    };
    view! {
        <div class="hidden w-32 items-center gap-1.5 @5xl:flex">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground rounded-full"
                attr:aria-label=move || mute_label_of(is_silent.get())
                on_click=move |_: ev::MouseEvent| {
                    act(store, |player| player.is_muted = !player.is_muted);
                }
            >
                <GlyphSwap
                    is_on=is_silent
                    on=|| view! { <VolumeXIcon /> }
                    off=|| view! { <Volume2Icon /> }
                />
            </Button>
            <Slider
                class="min-w-0 flex-1"
                value=value
                thumb_labels=vec!["Volume".to_string()]
                on_value_change=change
            />
        </div>
    }
}

fn empty_bar() -> AnyView {
    view! {
        <footer class="text-muted-foreground flex h-16 shrink-0 items-center justify-center text-[13px]">
            "The queue is empty. Pick a song to start."
        </footer>
    }
    .into_any()
}

#[component]
fn Bar(store: Store, #[prop(into)] track: Signal<&'static Track>) -> impl IntoView {
    let panel = Memo::new(move |_| store.with(|player| player.panel));
    let shows_lyrics = Signal::derive(move || panel.get() == Some(Panel::Lyrics));
    let shows_queue = Signal::derive(move || panel.get() == Some(Panel::Queue));
    let album = move || album_of(track.get().album);
    let cover = Signal::derive(move || album().title.to_string());
    let like = move || {
        let track = track.get();
        view! { <LikeButton store=store track=track class="hidden @md:inline-flex" /> }
    };
    let open_album = move |_| {
        let id = track.get_untracked().album;
        act(store, |player| player.go(Page::Album(id)));
    };
    view! {
        <footer
            aria-label="Now playing"
            class="grid shrink-0 grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 px-3 pt-2 pb-3 @4xl:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)_minmax(0,1fr)] @4xl:px-4 @4xl:py-2.5"
        >
            <div class="flex min-w-0 items-center gap-2.5">
                <button
                    type="button"
                    aria-label=move || format!("Open {}", album().title)
                    class="focus-visible:ring-ring/25 shrink-0 cursor-pointer rounded-md outline-none focus-visible:ring-[3px]"
                    on:click=open_album
                >
                    <MeshTile seed=cover class="block size-11 rounded-md" />
                </button>
                <div class="min-w-0">
                    <p class="truncate text-[13px] font-medium">{move || track.get().title}</p>
                    <p class="text-muted-foreground truncate text-xs">{move || album().artist}</p>
                </div>
                {like}
            </div>
            <div class="contents @4xl:flex @4xl:flex-col @4xl:items-center @4xl:gap-0.5">
                <Transport store=store />
                <div class="col-span-2 w-full @4xl:max-w-xl">
                    <Progress store=store track=track />
                </div>
            </div>
            <div class="col-span-2 flex items-center justify-end gap-1 @max-4xl:hidden @4xl:col-span-1">
                <Tool
                    label="Lyrics"
                    is_on=shows_lyrics
                    on_press=move |()| act(store, |player| player.toggle_panel(Panel::Lyrics))
                >
                    <CaptionsIcon />
                </Tool>
                <Tool
                    label="Queue"
                    is_on=shows_queue
                    on_press=move |()| act(store, |player| player.toggle_panel(Panel::Queue))
                >
                    <PlaylistIcon />
                </Tool>
                <Volume store=store />
            </div>
        </footer>
    }
}

#[component]
pub fn NowPlaying(store: Store) -> impl IntoView {
    let playing = Memo::new(move |_| store.with(|player| player.playing()));
    let has_track = Memo::new(move |_| playing.get().is_some());
    let track = Signal::derive(move || playing.get().unwrap_or(&TRACKS[0]));
    view! {
        <Show when=move || has_track.get() fallback=empty_bar>
            <Bar store=store track=track />
        </Show>
    }
}
