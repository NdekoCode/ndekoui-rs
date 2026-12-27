#![allow(dead_code, reason = "a player uses only some of the parts")]

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Function, Promise, Reflect};
use leptos::web_sys::{Element, Event, HtmlMediaElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{
    Backward10Icon, CircleAlertIcon, Forward10Icon, LoaderCircleIcon, PauseIcon, PlayIcon,
    RotateCcwIcon, Volume1Icon, Volume2Icon, VolumeXIcon,
};

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::media_scrubber::{Chapter, MediaScrubber};
use crate::components::ui::slider::Slider;

pub const TICK_MS: u64 = 100;

const BUFFER_PACE: f64 = 8.0;

const FIRST_BUFFER: f64 = 0.2;

const ARROW_STEP: f64 = 5_000.0;

const SKIP_STEP: f64 = 10_000.0;

const VOLUME_STEP: f64 = 5.0;

const FULL_VOLUME: f64 = 100.0;

const LOW_VOLUME: f64 = 50.0;

pub const SPEEDS: [f64; 6] = [1.0, 1.25, 1.5, 2.0, 0.5, 0.75];

const FRAME: &str = "focus-visible:ring-ring/25 relative outline-none focus-visible:ring-[3px]";

const PLAY: &str = "rounded-full";

const CLOCK: &str = "text-muted-foreground text-xs whitespace-nowrap tabular-nums";

const SPEED: &str = "min-w-11 rounded-md px-1.5 tabular-nums";

const FAILURE: &str = "bg-destructive/10 text-destructive-ink flex flex-wrap items-center gap-2 rounded-md px-2.5 py-1.5 text-xs transition-opacity duration-200 starting:opacity-0 [&_svg]:size-3.5";

const LOADED_ENOUGH: u16 = 3;

const EVENTS: [&str; 16] = [
    "loadstart",
    "loadedmetadata",
    "durationchange",
    "progress",
    "timeupdate",
    "play",
    "playing",
    "pause",
    "waiting",
    "seeked",
    "ended",
    "volumechange",
    "ratechange",
    "error",
    "enterpictureinpicture",
    "leavepictureinpicture",
];

const PLAYED_MEDIA: &str =
    "[data-slot=media-frame] audio, [data-slot=media-frame] video:not([data-scene])";

const FULLSCREEN_CHANGE: &str = "fullscreenchange";

fn field_of(target: &JsValue, name: &str) -> Option<JsValue> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(target, &key).ok()?;
    let is_empty = found.is_null() || found.is_undefined();
    (!is_empty).then_some(found)
}

fn wait_quietly(promise: Promise) {
    spawn_local(async move {
        let _ = JsFuture::from(promise).await;
    });
}

fn call_method(target: &JsValue, name: &str) {
    let Some(method) = field_of(target, name) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let Ok(answer) = method.call0(target) else {
        return;
    };
    if let Ok(promise) = answer.dyn_into::<Promise>() {
        wait_quietly(promise);
    }
}

fn seconds_to_ms(seconds: f64) -> f64 {
    if seconds.is_finite() {
        return seconds * 1000.0;
    }
    0.0
}

fn buffered_seconds_of(media: &HtmlMediaElement) -> Option<f64> {
    let ranges = field_of(media, "buffered")?;
    let count = field_of(&ranges, "length")?.as_f64()?;
    if count < 1.0 {
        return None;
    }
    let end = field_of(&ranges, "end")?.dyn_into::<Function>().ok()?;
    let last = JsValue::from_f64(count - 1.0);
    let seconds = end.call1(&ranges, &last).ok()?;
    seconds.as_f64()
}

fn is_in_picture(media: &HtmlMediaElement) -> bool {
    let page = document();
    let shown = field_of(&page, "pictureInPictureElement");
    let Some(shown) = shown else {
        return false;
    };
    let media: &JsValue = media.as_ref();
    shown == *media
}

struct MediaWatch {
    root: Element,
    hear: Closure<dyn Fn(Event)>,
}

impl MediaWatch {
    fn start(root: Element, player: MediaPlayer) -> Self {
        let hear = Closure::<dyn Fn(Event)>::new(move |event: Event| player.hear(&event));
        let listener = hear.as_ref().unchecked_ref();
        for name in EVENTS {
            let _ = root.add_event_listener_with_callback_and_bool(name, listener, true);
        }
        let _ = root.add_event_listener_with_callback_and_bool(FULLSCREEN_CHANGE, listener, true);
        Self { root, hear }
    }
}

impl Drop for MediaWatch {
    fn drop(&mut self) {
        let listener = self.hear.as_ref().unchecked_ref();
        for name in EVENTS {
            let _ = self
                .root
                .remove_event_listener_with_callback_and_bool(name, listener, true);
        }
        let _ = self.root.remove_event_listener_with_callback_and_bool(
            FULLSCREEN_CHANGE,
            listener,
            true,
        );
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaOptions {
    pub src: Option<String>,
    pub duration: f64,
    pub position: f64,
    pub can_be_silent: bool,
}

impl MediaOptions {
    pub fn simulated(duration: f64) -> Self {
        Self {
            duration,
            ..Self::default()
        }
    }

    pub fn source(src: impl Into<String>) -> Self {
        Self {
            src: Some(src.into()),
            ..Self::default()
        }
    }

    pub fn or_silent(self, duration: f64) -> Self {
        Self {
            duration,
            can_be_silent: true,
            ..self
        }
    }

    pub fn starting_at(self, position: f64) -> Self {
        Self { position, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayState {
    Waiting,
    Playing,
    Paused,
    Ended,
}

impl PlayState {
    fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Playing => "playing",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Waiting | Self::Playing => "Pause",
            Self::Paused => "Play",
            Self::Ended => "Play again",
        }
    }
}

#[derive(Clone, Copy)]
pub struct MediaPlayer {
    pub source: RwSignal<Option<String>>,
    pub position: RwSignal<f64>,
    pub duration: RwSignal<f64>,
    pub buffered: RwSignal<f64>,
    pub volume: RwSignal<f64>,
    pub speed: RwSignal<f64>,
    pub is_playing: RwSignal<bool>,
    pub has_ended: RwSignal<bool>,
    pub is_muted: RwSignal<bool>,
    pub is_looping: RwSignal<bool>,
    pub is_waiting: RwSignal<bool>,
    pub has_failed: RwSignal<bool>,
    pub is_fullscreen: RwSignal<bool>,
    pub is_in_picture: RwSignal<bool>,
    wants_play: StoredValue<bool>,
    can_be_silent: StoredValue<bool>,
    start: StoredValue<f64>,
    root: StoredValue<Option<Element>, LocalStorage>,
}

impl MediaPlayer {
    fn new(options: MediaOptions) -> Self {
        let buffered = options.duration * FIRST_BUFFER;
        Self {
            source: RwSignal::new(options.src),
            position: RwSignal::new(options.position),
            duration: RwSignal::new(options.duration),
            buffered: RwSignal::new(buffered.max(options.position)),
            volume: RwSignal::new(FULL_VOLUME),
            speed: RwSignal::new(1.0),
            is_playing: RwSignal::new(false),
            has_ended: RwSignal::new(false),
            is_muted: RwSignal::new(false),
            is_looping: RwSignal::new(false),
            is_waiting: RwSignal::new(false),
            has_failed: RwSignal::new(false),
            is_fullscreen: RwSignal::new(false),
            is_in_picture: RwSignal::new(false),
            wants_play: StoredValue::new(false),
            can_be_silent: StoredValue::new(options.can_be_silent),
            start: StoredValue::new(options.position),
            root: StoredValue::new_local(None),
        }
    }

    pub fn position(self) -> f64 {
        self.position.get()
    }

    pub fn duration(self) -> f64 {
        self.duration.get()
    }

    pub fn is_playing(self) -> bool {
        self.is_playing.get()
    }

    pub fn has_ended(self) -> bool {
        self.has_ended.get()
    }

    pub fn shown_volume(self) -> f64 {
        if self.is_muted.get() {
            return 0.0;
        }
        self.volume.get()
    }

    pub fn play_state(self) -> PlayState {
        if self.is_waiting.get() {
            return PlayState::Waiting;
        }
        if self.is_playing() {
            return PlayState::Playing;
        }
        if self.has_ended() {
            return PlayState::Ended;
        }
        PlayState::Paused
    }

    fn has_source(self) -> bool {
        self.source.with_untracked(Option::is_some)
    }

    pub fn media(self) -> Option<HtmlMediaElement> {
        let root = self.root.try_get_value().flatten()?;
        let found = root
            .query_selector("audio, video:not([data-scene])")
            .ok()??;
        found.dyn_into::<HtmlMediaElement>().ok()
    }

    fn start_media(self) {
        let Some(media) = self.media() else {
            return;
        };
        if let Ok(playback) = media.play() {
            wait_quietly(playback);
        }
    }

    pub fn play(self) {
        if self.has_ended.get_untracked() {
            self.seek(0.0);
        }
        self.wants_play.set_value(true);
        self.start_media();
        if !self.has_source() {
            self.is_playing.set(true);
        }
    }

    pub fn pause(self) {
        self.wants_play.set_value(false);
        if let Some(media) = self.media() {
            let _ = media.pause();
        }
        if !self.has_source() {
            self.is_playing.set(false);
        }
    }

    pub fn toggle(self) {
        if self.is_playing.get_untracked() {
            self.pause();
            return;
        }
        self.play();
    }

    pub fn seek(self, target: f64) {
        let duration = self.duration.get_untracked();
        let next = target.min(duration).max(0.0);
        self.position.set(next);
        self.has_ended.set(false);
        let loaded = self.buffered.get_untracked();
        if !self.has_source() {
            self.buffered.set(loaded.max(next));
        }
        if let Some(media) = self.media() {
            media.set_current_time(next / 1000.0);
        }
    }

    pub fn skip(self, distance: f64) {
        let position = self.position.get_untracked();
        self.seek(position + distance);
    }

    pub fn set_volume(self, next: f64) {
        let bounded = next.clamp(0.0, FULL_VOLUME);
        self.volume.set(bounded);
        if let Some(media) = self.media() {
            media.set_volume(bounded / FULL_VOLUME);
        }
        self.set_muted(false);
    }

    pub fn set_muted(self, next: bool) {
        self.is_muted.set(next);
        if let Some(media) = self.media() {
            media.set_muted(next);
        }
    }

    pub fn toggle_mute(self) {
        let is_muted = self.is_muted.get_untracked();
        self.set_muted(!is_muted);
    }

    pub fn set_speed(self, next: f64) {
        self.speed.set(next);
        if let Some(media) = self.media() {
            media.set_default_playback_rate(next);
            media.set_playback_rate(next);
        }
    }

    pub fn set_looping(self, next: bool) {
        self.is_looping.set(next);
        if let Some(media) = self.media() {
            media.set_loop(next);
        }
    }

    pub fn toggle_fullscreen(self) {
        let Some(root) = self.root.try_get_value().flatten() else {
            return;
        };
        if self.is_fullscreen.get_untracked() {
            call_method(&document(), "exitFullscreen");
            return;
        }
        call_method(&root, "requestFullscreen");
    }

    pub fn toggle_picture(self) {
        let Some(media) = self.media() else {
            return;
        };
        if is_in_picture(&media) {
            call_method(&document(), "exitPictureInPicture");
            return;
        }
        call_method(&media, "requestPictureInPicture");
    }

    pub fn reload(self) {
        self.has_failed.set(false);
        if let Some(media) = self.media() {
            media.load();
        }
    }

    pub fn load(self, options: MediaOptions) {
        self.can_be_silent.set_value(options.can_be_silent);
        self.start.set_value(options.position);
        self.source.set(options.src);
        self.position.set(options.position);
        self.duration.set(options.duration);
        self.buffered.set(options.duration * FIRST_BUFFER);
        self.has_ended.set(false);
        self.has_failed.set(false);
    }

    pub fn press_key(self, event: &ev::KeyboardEvent) -> bool {
        if has_command_key(event) {
            return false;
        }
        let key = event.key();
        match key.as_str() {
            " " | "k" | "K" => self.toggle(),
            "j" | "J" => self.skip(-SKIP_STEP),
            "l" | "L" => self.skip(SKIP_STEP),
            "ArrowLeft" => self.skip(-ARROW_STEP),
            "ArrowRight" => self.skip(ARROW_STEP),
            "ArrowUp" => self.change_volume(VOLUME_STEP),
            "ArrowDown" => self.change_volume(-VOLUME_STEP),
            "m" | "M" => self.toggle_mute(),
            _ => return false,
        }
        event.prevent_default();
        true
    }

    fn change_volume(self, step: f64) {
        let volume = self.volume.get_untracked();
        self.set_volume(volume + step);
    }

    fn tick(self) {
        let speed = self.speed.get_untracked();
        let duration = self.duration.get_untracked();
        let current = self.position.get_untracked();
        let step = TICK_MS as f64 * speed;
        let next = current + step;
        if next < duration {
            self.position.set(next);
            self.fill_buffer(step, duration);
            return;
        }
        if self.is_looping.get_untracked() {
            self.position.set(0.0);
            return;
        }
        self.position.set(duration);
        self.is_playing.set(false);
        self.has_ended.set(true);
    }

    fn fill_buffer(self, step: f64, duration: f64) {
        let loaded = self.buffered.get_untracked();
        if loaded >= duration {
            return;
        }
        let next = loaded + step * BUFFER_PACE;
        self.buffered.set(next.min(duration));
    }

    fn hear(self, event: &Event) {
        let kind = event.type_();
        if kind == FULLSCREEN_CHANGE {
            self.read_fullscreen();
            return;
        }
        let is_new_file = kind == "loadstart";
        let wants_play = self.wants_play.get_value();
        let should_start = is_new_file && wants_play;
        if should_start {
            self.start_media();
        }
        if kind == "loadedmetadata" {
            self.go_to_start();
        }
        if kind == "play" {
            self.pause_others();
        }
        self.read_media();
    }

    fn pause_others(self) {
        let own = self.media();
        let Ok(found) = document().query_selector_all(PLAYED_MEDIA) else {
            return;
        };
        for index in 0..found.length() {
            let media = found.get(index);
            let media = media.and_then(|node| node.dyn_into::<HtmlMediaElement>().ok());
            let is_own = media == own;
            if is_own {
                continue;
            }
            if let Some(media) = media {
                let _ = media.pause();
            }
        }
    }

    fn read_fullscreen(self) {
        let root = self.root.try_get_value().flatten();
        let shown = document().fullscreen_element();
        let fills_screen = shown.is_some() && shown == root;
        write_if_changed(self.is_fullscreen, fills_screen);
    }

    fn go_to_start(self) {
        let start = self.start.get_value();
        if start <= 0.0 {
            return;
        }
        if let Some(media) = self.media() {
            media.set_current_time(start / 1000.0);
        }
        self.start.set_value(0.0);
    }

    fn read_media(self) {
        let Some(media) = self.media() else {
            return;
        };
        let has_ended = media.ended();
        let is_running = !media.paused();
        let is_loaded = media.ready_state() >= LOADED_ENOUGH;
        let loaded = buffered_seconds_of(&media).unwrap_or_default();
        let has_failed = field_of(&media, "error").is_some();
        let goes_silent = has_failed && self.can_be_silent.get_value();
        if goes_silent {
            self.is_playing.set(is_running);
            self.is_waiting.set(false);
            self.source.set(None);
            return;
        }
        let has_opened = media.ready_state() > 0;
        if has_opened {
            write_if_changed(self.position, seconds_to_ms(media.current_time()));
        }
        let has_length = media.duration().is_finite();
        if has_length {
            write_if_changed(self.duration, seconds_to_ms(media.duration()));
        }
        write_if_changed(self.buffered, seconds_to_ms(loaded));
        write_if_changed(self.volume, media.volume() * FULL_VOLUME);
        write_if_changed(self.speed, media.playback_rate());
        write_if_changed(self.is_playing, is_running && !has_ended);
        write_if_changed(self.has_ended, has_ended);
        write_if_changed(self.is_muted, media.muted());
        write_if_changed(self.is_waiting, is_running && !is_loaded);
        write_if_changed(self.has_failed, has_failed);
        write_if_changed(self.is_in_picture, is_in_picture(&media));
    }
}

fn write_if_changed<T>(signal: RwSignal<T>, value: T)
where
    T: PartialEq + Send + Sync + 'static,
{
    let is_same = signal.with_untracked(|current| *current == value);
    if is_same {
        return;
    }
    signal.set(value);
}

pub fn has_command_key(event: &ev::KeyboardEvent) -> bool {
    let has_control = event.ctrl_key();
    let has_meta = event.meta_key();
    let has_alt = event.alt_key();
    has_control || has_meta || has_alt
}

pub fn use_media_player(options: MediaOptions) -> MediaPlayer {
    let player = MediaPlayer::new(options);
    Effect::new(move |_| {
        let is_playing = player.is_playing();
        let is_simulated = player.source.with(Option::is_none);
        let should_tick = is_playing && is_simulated;
        if !should_tick {
            return;
        }
        let timer = start_interval(move || player.tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    player
}

#[component]
pub fn MediaFrame(
    player: MediaPlayer,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_key: Option<Callback<ev::KeyboardEvent>>,
    children: Children,
) -> impl IntoView {
    let frame = NodeRef::<Div>::new();
    let watch = StoredValue::new_local(None::<MediaWatch>);
    Effect::new(move |_| {
        let Some(root) = frame.get() else {
            return;
        };
        let root: Element = root.unchecked_into();
        player.root.set_value(Some(root.clone()));
        let started = MediaWatch::start(root, player);
        watch.set_value(Some(started));
        player.read_media();
    });
    let press_key = move |event: ev::KeyboardEvent| {
        if let Some(on_key) = on_key {
            on_key.run(event);
            return;
        }
        player.press_key(&event);
    };
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[FRAME, &extra])
    };
    view! {
        <div
            node_ref=frame
            data-slot="media-frame"
            role="group"
            tabindex="0"
            aria-label=move || label.get()
            class=classes
            on:keydown=press_key
        >
            {children()}
        </div>
    }
}

#[component]
pub fn AudioPlayer(
    player: MediaPlayer,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let has_source = move || player.source.with(Option::is_some);
    view! {
        <MediaFrame player=player label=label class=class>
            <Show when=has_source>
                <audio src=move || player.source.get() preload="metadata" class="hidden"></audio>
            </Show>
            {children()}
        </MediaFrame>
    }
}

#[component]
pub fn MediaControls(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let keep_space = move |event: ev::KeyboardEvent| {
        let is_space = event.key() == " ";
        if is_space {
            event.stop_propagation();
        }
    };
    view! {
        <div data-slot="media-controls" class=move || class.get() on:keydown=keep_space>
            {children()}
        </div>
    }
}

fn is_media_key(key: &str) -> bool {
    let is_arrow = key.starts_with("Arrow");
    let is_character = key.chars().count() == 1;
    is_arrow || is_character
}

#[component]
pub fn MediaKeyGuard(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let keep_keys = move |event: ev::KeyboardEvent| {
        if is_media_key(&event.key()) {
            event.stop_propagation();
        }
    };
    view! {
        <div class=move || class.get() on:keydown=keep_keys>
            {children()}
        </div>
    }
}

pub fn play_glyph_of(state: PlayState) -> AnyView {
    match state {
        PlayState::Waiting => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        PlayState::Playing => view! { <PauseIcon /> }.into_any(),
        PlayState::Paused => view! { <PlayIcon /> }.into_any(),
        PlayState::Ended => view! { <RotateCcwIcon /> }.into_any(),
    }
}

#[component]
pub fn PlayButton(
    player: MediaPlayer,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconLg.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = Memo::new(move |_| player.play_state());
    let key = Signal::derive(move || state.get().key().to_string());
    let classes = Signal::derive(move || {
        let extra = class.get().unwrap_or_default();
        cn(&[PLAY, &extra])
    });
    view! {
        <Button
            r#type="button"
            variant=variant
            size=size
            class=classes
            on_click=move |_: ev::MouseEvent| player.toggle()
            attr:aria-label=move || state.get().label()
            attr:title=move || state.get().label()
        >
            <Swap swap_key=key>{move || play_glyph_of(state.get())}</Swap>
        </Button>
    }
}

fn skip_label_of(seconds: f64) -> String {
    let distance = seconds.abs() / 1000.0;
    if seconds < 0.0 {
        return format!("Back {distance} seconds");
    }
    format!("Forward {distance} seconds")
}

fn skip_glyph_of(is_back: bool) -> AnyView {
    if is_back {
        return view! { <Backward10Icon /> }.into_any();
    }
    view! { <Forward10Icon /> }.into_any()
}

#[component]
pub fn SkipButton(
    player: MediaPlayer,
    #[prop(default = SKIP_STEP)] distance: f64,
    #[prop(into, default = ButtonSize::Icon.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let label = skip_label_of(distance);
    let is_back = distance < 0.0;
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=size
            class=class
            on_click=move |_: ev::MouseEvent| player.skip(distance)
            attr:aria-label=label.clone()
            attr:title=label
        >
            {skip_glyph_of(is_back)}
        </Button>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClockReading {
    #[default]
    Both,
    Elapsed,
    Remaining,
    Duration,
}

fn clock_text_of(reading: ClockReading, position: f64, duration: f64) -> String {
    let elapsed = format_clock(position);
    let total = format_clock(duration);
    match reading {
        ClockReading::Both => format!("{elapsed} / {total}"),
        ClockReading::Elapsed => elapsed,
        ClockReading::Duration => total,
        ClockReading::Remaining => {
            let left = format_clock(duration - position);
            format!("-{left}")
        }
    }
}

#[component]
pub fn MediaClock(
    player: MediaPlayer,
    #[prop(into, optional)] reading: Signal<ClockReading>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let text = Memo::new(move |_| {
        let shown = reading.get();
        clock_text_of(shown, player.position(), player.duration())
    });
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[CLOCK, &extra])
    };
    view! { <span class=classes>{move || text.get()}</span> }
}

#[component]
pub fn MediaSeekBar(
    player: MediaPlayer,
    #[prop(into, optional)] chapters: Signal<Vec<Chapter>>,
    #[prop(into, optional)] preview: Option<Callback<f64, AnyView>>,
    #[prop(into, default = "Seek".into())] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MediaScrubber
            position=player.position
            duration=player.duration
            buffered=player.buffered
            chapters=chapters
            nostrip:preview=preview
            label=label
            class=class
            on_seek=move |target: f64| player.seek(target)
        />
    }
}

fn volume_key_of(volume: f64) -> &'static str {
    if volume <= 0.0 {
        return "off";
    }
    if volume < LOW_VOLUME {
        return "low";
    }
    "high"
}

fn volume_glyph_of(key: &str) -> AnyView {
    match key {
        "off" => view! { <VolumeXIcon /> }.into_any(),
        "low" => view! { <Volume1Icon /> }.into_any(),
        _ => view! { <Volume2Icon /> }.into_any(),
    }
}

fn mute_label_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

#[component]
pub fn MuteButton(
    player: MediaPlayer,
    #[prop(into, default = ButtonSize::Icon.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let key = Memo::new(move |_| volume_key_of(player.shown_volume()));
    let swap_key = Signal::derive(move || key.get().to_string());
    let label = move || mute_label_of(player.is_muted.get());
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=size
            class=class
            on_click=move |_: ev::MouseEvent| player.toggle_mute()
            attr:aria-label=label
            attr:title=label
        >
            <Swap swap_key=swap_key>{move || volume_glyph_of(key.get())}</Swap>
        </Button>
    }
}

#[component]
pub fn VolumeControl(
    player: MediaPlayer,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&["flex items-center gap-1.5", &extra])
    };
    let value = Signal::derive(move || vec![player.shown_volume()]);
    let change = move |values: Vec<f64>| {
        let next = values.first().copied().unwrap_or_default();
        player.set_volume(next);
    };
    view! {
        <div class=classes>
            <MuteButton player=player />
            <MediaKeyGuard class="w-20">
                <Slider
                    value=value
                    on_value_change=change
                    thumb_labels=vec!["Volume".to_string()]
                    thumb_class="size-3"
                />
            </MediaKeyGuard>
        </div>
    }
}

pub fn next_speed_of(speed: f64) -> f64 {
    let index = SPEEDS.iter().position(|candidate| *candidate == speed);
    let following = index.map_or(0, |index| index + 1);
    SPEEDS.get(following).copied().unwrap_or(1.0)
}

#[component]
pub fn SpeedButton(
    player: MediaPlayer,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let speed = Signal::derive(move || player.speed.get().to_string());
    let classes = Signal::derive(move || {
        let extra = class.get().unwrap_or_default();
        cn(&[SPEED, &extra])
    });
    let label = move || {
        let speed = speed.get();
        format!("Speed {speed}x, change it")
    };
    let change = move |_: ev::MouseEvent| {
        let current = player.speed.get_untracked();
        player.set_speed(next_speed_of(current));
    };
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            class=classes
            on_click=change
            attr:aria-label=label
            attr:title="Speed"
        >
            <Swap swap_key=speed>{move || speed.get()} "x"</Swap>
        </Button>
    }
}

#[component]
pub fn MediaFailure(
    player: MediaPlayer,
    #[prop(into, default = "This file could not be played".into())] message: Signal<String>,
) -> impl IntoView {
    view! {
        <div role="status">
            <Show when=move || player.has_failed.get()>
                <div class=FAILURE>
                    <CircleAlertIcon />
                    <span class="flex-1">{move || message.get()}</span>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| player.reload()
                    >
                        "Try again"
                    </Button>
                </div>
            </Show>
        </div>
    }
}
